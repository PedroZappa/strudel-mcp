#!/usr/bin/env node
/**
 * Opt-in latency and memory baseline for `strudel-mcp` over stdio JSON-RPC.
 *
 * This harness is deliberately outside `make check`, `make verify` and CI.
 * It measures a locally built release binary by spawning one server per
 * iteration and issuing discovery and tool calls; no audio, network or
 * untrusted code execution is involved.
 *
 * Usage:
 *   NO_COLOR=1 make build-release
 *   node scripts/bench.mjs [--iterations 20] [--json]
 *
 * Environment:
 *   STRUDEL_MCP_BENCH_BINARY  path to the release binary
 *   STRUDEL_MCP_BENCH_ITERATIONS  iteration count (default 20)
 */

import { spawn } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { resolve } from 'node:path';

const BINARY = resolve(
  process.env.STRUDEL_MCP_BENCH_BINARY || 'target/release/strudel-mcp',
);
const ITERATIONS = Number(process.env.STRUDEL_MCP_BENCH_ITERATIONS || 20);
const JSON_OUTPUT = process.argv.includes('--json');
const index = process.argv.indexOf('--iterations');
const COUNT = index !== -1 ? Number(process.argv[index + 1]) : ITERATIONS;

if (!Number.isInteger(COUNT) || COUNT < 1) {
  throw new Error('--iterations must be a positive integer');
}

/** @type {Record<string, {name: string, arguments: object}>} */
const CALLS = {
  lookup: { name: 'strudel_lookup', arguments: { query: 'jux', limit: 5 } },
  inspect: {
    name: 'strudel_inspect',
    arguments: {
      source: 'stack(s("bd sd"), note("c3 e3 g3").slow(2)).layer(x => x.echo(2, 1/8))',
    },
  },
  parse_mini: { name: 'strudel_parse_mini', arguments: { source: '<bd hh>*2 [bd bd]' } },
};

/**
 * Percentile from a sorted numeric sample using nearest-rank.
 *
 * @param {number[]} values Sorted samples.
 * @param {number} quantile Quantile in [0, 1].
 * @returns {number} Percentile value.
 */
function percentile(values, quantile) {
  const rank = Math.max(1, Math.ceil(quantile * values.length));
  return values[rank - 1];
}

/**
 * Summarize one measured series.
 *
 * @param {number[]} samples Measured durations in ms.
 * @returns {{n: number, p50: number, p95: number, p99: number, min: number, max: number}}
 *   Summary in ms.
 */
function summarize(samples) {
  const sorted = [...samples].sort((a, b) => a - b);
  return {
    n: sorted.length,
    p50: Number(percentile(sorted, 0.50).toFixed(2)),
    p95: Number(percentile(sorted, 0.95).toFixed(2)),
    p99: Number(percentile(sorted, 0.99).toFixed(2)),
    min: Number(sorted[0].toFixed(2)),
    max: Number(sorted[sorted.length - 1].toFixed(2)),
  };
}

/**
 * Read peak resident memory (VmHWM) for a Linux process.
 *
 * @param {number} pid Child process id.
 * @returns {number|null} Peak RSS in MiB, or null when unavailable.
 */
function peakRssMib(pid) {
  try {
    const status = readFileSync(`/proc/${pid}/status`, 'utf8');
    const match = /^VmHWM:\s+(\d+)\s+kB$/m.exec(status);
    return match ? Number((Number(match[1]) / 1024).toFixed(2)) : null;
  } catch {
    return null;
  }
}

/**
 * One spawned server session with JSON-RPC request/response helpers.
 *
 * @param {number} runIndex Iteration index for request ids.
 * @returns {Promise<object>} Session handle.
 */
async function openSession(runIndex) {
  const start = performance.now();
  const child = spawn(BINARY, [], { stdio: ['pipe', 'pipe', 'pipe'] });
  /** @type {Array<(value: any) => void>} */
  const waiters = [];
  let nextId = 1;
  let startupMs = null;

  const lines = createInterface({ input: child.stdout });
  lines.on('line', (line) => {
    if (!line.trim()) return;
    const message = JSON.parse(line);
    if (message.id === undefined) return;
    const waiter = waiters[message.id];
    if (waiter) {
      delete waiters[message.id];
      waiter(message);
    }
  });

  /**
   * Send one JSON-RPC request and wait for its matching response.
   *
   * @param {string} method RPC method.
   * @param {object} [params] Optional params.
   * @returns {Promise<any>} Parsed response.
   */
  function request(method, params) {
    return new Promise((done, fail) => {
      const id = nextId++;
      waiters[id] = (message) => {
        if (message.error) {
          fail(new Error(`${method}: ${JSON.stringify(message.error)}`));
        } else if (message.result?.isError) {
          fail(new Error(`${method}: tool error ${JSON.stringify(message.result)}`));
        } else {
          done(message);
        }
      };
      child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', id, method, params })}\n`);
    });
  }

  /**
   * Send a notification with no response.
   *
   * @param {string} method RPC method.
   * @returns {void} Nothing.
   */
  function notify(method) {
    child.stdin.write(`${JSON.stringify({ jsonrpc: '2.0', method })}\n`);
  }

  /** @type {Promise<void>} */
  const exited = new Promise((done) => child.once('exit', () => done()));

  const init = await request('initialize', {
    protocolVersion: '2025-11-25',
    capabilities: {},
    clientInfo: { name: 'strudel-mcp-bench', version: '1.0.0' },
  });
  if (!init.result?.serverInfo?.name) throw new Error('invalid initialize result');
  startupMs = performance.now() - start;
  notify('notifications/initialized');

  return { child, exited, request, notify, startupMs, runIndex };
}

/** @type {Record<string, number[]>} */
const samples = {
  startup_ms: [],
  discovery_ms: [],
  lookup_ms: [],
  inspect_ms: [],
  parse_mini_ms: [],
};
/** @type {number[]} */
const rssMib = [];

for (let i = 0; i < COUNT; i += 1) {
  const session = await openSession(i);
  samples.startup_ms.push(session.startupMs);

  let t = performance.now();
  const listed = await session.request('tools/list', {});
  samples.discovery_ms.push(performance.now() - t);
  const names = listed.result?.tools?.map((/** @type {any} */ tool) => tool.name) || [];
  if (names.length !== 14) throw new Error(`expected 14 tools, got ${names.length}`);

  for (const [key, call] of Object.entries(CALLS)) {
    t = performance.now();
    const response = await session.request('tools/call', call);
    if (!response.result) throw new Error(`${key}: empty tool result`);
    /** @type {Record<string, number[]>} */ (samples)[`${key}_ms`].push(performance.now() - t);
  }

  const peak = peakRssMib(session.child.pid);
  if (peak !== null) rssMib.push(peak);
  session.child.kill('SIGTERM');
  await session.exited;
}

const summary = Object.fromEntries(
  Object.entries(samples).map(([key, values]) => [key, summarize(values)]),
);
summary.peak_rss_mib = rssMib.length ? summarize(rssMib) : null;

if (JSON_OUTPUT) {
  process.stdout.write(`${JSON.stringify({ binary: BINARY, iterations: COUNT, summary }, null, 2)}\n`);
} else {
  process.stdout.write(`strudel-mcp baseline (${COUNT} iterations, ${BINARY})\n`);
  for (const [key, stat] of Object.entries(summary)) {
    if (!stat) continue;
    process.stdout.write(
      `${key.padEnd(16)} p50=${stat.p50} p95=${stat.p95} p99=${stat.p99} ` +
      `min=${stat.min} max=${stat.max} (n=${stat.n})\n`,
    );
  }
}
