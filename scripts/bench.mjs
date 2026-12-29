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
 *   node scripts/bench.mjs [--iterations 20] [--json] [--out benchmarks/baseline.json]
 *
 * The JSON report includes artifact and environment provenance plus a startup
 * profile (serverInfo, capabilities and tool names) for attribution. No
 * threshold or pass/fail gate is encoded in this harness.
 *
 * Environment:
 *   STRUDEL_MCP_BENCH_BINARY  path to the release binary
 *   STRUDEL_MCP_BENCH_ITERATIONS  iteration count (default 20)
 */

import { execFileSync, spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { createInterface } from 'node:readline';
import { dirname, resolve } from 'node:path';

const BINARY = resolve(
  process.env.STRUDEL_MCP_BENCH_BINARY || 'target/release/strudel-mcp',
);
const ITERATIONS = Number(process.env.STRUDEL_MCP_BENCH_ITERATIONS || 20);
const JSON_OUTPUT = process.argv.includes('--json');
const index = process.argv.indexOf('--iterations');
const COUNT = index !== -1 ? Number(process.argv[index + 1]) : ITERATIONS;
const outIndex = process.argv.indexOf('--out');
const OUT_PATH = outIndex !== -1 ? resolve(process.argv[outIndex + 1]) : null;

/**
 * Run a read-only command and return trimmed stdout, or null when unavailable.
 *
 * @param {string} command Executable.
 * @param {string[]} args Arguments.
 * @returns {string|null} Trimmed stdout or null.
 */
function tryCommand(command, args) {
  try {
    return execFileSync(command, args, { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return null;
  }
}

/**
 * Collect environment and artifact provenance for a benchmark report.
 *
 * @returns {object} Provenance metadata.
 */
function collectProvenance() {
  let binarySha256 = null;
  try {
    binarySha256 = createHash('sha256').update(readFileSync(BINARY)).digest('hex');
  } catch {
    binarySha256 = null;
  }
  const cpuModel = (() => {
    try {
      const info = readFileSync('/proc/cpuinfo', 'utf8');
      return /^model name\s*:\s*(.+)$/m.exec(info)?.[1] ?? null;
    } catch {
      return null;
    }
  })();
  const atlasPin = /name = "strudel-atlas"\s*\nversion = "([^"]+)"/.exec(
    (() => { try { return readFileSync('Cargo.lock', 'utf8'); } catch { return ''; } })(),
  )?.[1] ?? null;
  return {
    recordedAt: new Date().toISOString(),
    binary: BINARY,
    binarySha256,
    gitCommit: tryCommand('git', ['rev-parse', 'HEAD']),
    gitDirty: tryCommand('git', ['status', '--porcelain']) !== '',
    workspaceVersion: /version = "([^"]+)"/.exec(
      (() => { try { return readFileSync('Cargo.toml', 'utf8'); } catch { return ''; } })(),
    )?.[1] ?? null,
    atlasPin,
    rustcVersion: tryCommand('rustc', ['--version']),
    nodeVersion: process.version,
    os: process.platform,
    arch: process.arch,
    cpuModel,
    logicalCpus: (() => { try { return readFileSync('/proc/cpuinfo', 'utf8').match(/^processor\b/gm)?.length ?? null; } catch { return null; } })(),
    totalMemoryBytes: (() => {
      try {
        const match = /^MemTotal:\s+(\d+)\s+kB$/m.exec(readFileSync('/proc/meminfo', 'utf8'));
        return match ? Number(match[1]) * 1024 : null;
      } catch { return null; }
    })(),
  };
}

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
  const spawnMs = performance.now() - start;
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
  const initializeMs = performance.now() - start - spawnMs;
  startupMs = spawnMs + initializeMs;
  notify('notifications/initialized');

  return {
    child, exited, request, notify, startupMs, spawnMs, initializeMs, runIndex,
    serverInfo: init.result.serverInfo,
    capabilities: init.result.capabilities ?? {},
  };
}

/** @type {Record<string, number[]>} */
const samples = {
  startup_ms: [],
  spawn_ms: [],
  initialize_ms: [],
  discovery_ms: [],
  lookup_ms: [],
  inspect_ms: [],
  parse_mini_ms: [],
};
/** @type {number[]} */
const rssMib = [];
/** @type {object|null} */
let startupProfile = null;

for (let i = 0; i < COUNT; i += 1) {
  const session = await openSession(i);
  samples.startup_ms.push(session.startupMs);
  samples.spawn_ms.push(session.spawnMs);
  samples.initialize_ms.push(session.initializeMs);
  if (startupProfile === null) {
    startupProfile = {
      serverInfo: session.serverInfo,
      capabilities: session.capabilities,
    };
  }

  let t = performance.now();
  const listed = await session.request('tools/list', {});
  samples.discovery_ms.push(performance.now() - t);
  const names = listed.result?.tools?.map((/** @type {any} */ tool) => tool.name) || [];
  if (names.length !== 14) throw new Error(`expected 14 tools, got ${names.length}`);
  if (startupProfile && !startupProfile.toolNames) startupProfile.toolNames = names;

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

const report = {
  provenance: collectProvenance(),
  iterations: COUNT,
  startupProfile,
  summary,
};
if (OUT_PATH) {
  mkdirSync(dirname(OUT_PATH), { recursive: true });
  writeFileSync(OUT_PATH, `${JSON.stringify(report, null, 2)}\n`);
  process.stdout.write(`Wrote ${OUT_PATH}\n`);
} else if (JSON_OUTPUT) {
  process.stdout.write(`${JSON.stringify(report, null, 2)}\n`);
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
