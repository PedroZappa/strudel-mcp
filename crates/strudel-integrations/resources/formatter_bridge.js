#!/usr/bin/env node
// Thin newline-delimited JSON bridge around strudel-formatter.
// Owned by strudel-mcp; all formatting rules stay in the pinned npm package.

'use strict';

const { createFormatter } = require('strudel-formatter');

function reply(value) {
  process.stdout.write(`${JSON.stringify(value)}\n`);
}

function handle(line) {
  let request;
  try {
    request = JSON.parse(line);
  } catch (error) {
    reply({ error: { code: 'invalid_json', message: String(error) } });
    return;
  }

  try {
    const formatter = createFormatter(request.options || undefined);
    if (request.mode === 'format') {
      reply({ result: formatter.format(request.source) });
    } else if (request.mode === 'check') {
      reply({ result: formatter.check(request.source) });
    } else {
      reply({ error: { code: 'unsupported_mode', message: `unknown mode: ${request.mode}` } });
    }
  } catch (error) {
    reply({
      error: {
        code: (error && error.name) || 'formatter_error',
        message: (error && error.message) || String(error),
      },
    });
  }
}

let buffer = '';
process.stdin.setEncoding('utf8');
process.stdin.on('data', (chunk) => {
  buffer += chunk;
  let index;
  while ((index = buffer.indexOf('\n')) !== -1) {
    const line = buffer.slice(0, index);
    buffer = buffer.slice(index + 1);
    if (line.trim().length > 0) handle(line);
  }
});
process.stdin.on('end', () => process.exit(0));
