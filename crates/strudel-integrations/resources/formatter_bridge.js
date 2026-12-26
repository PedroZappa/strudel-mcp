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
      reply({ result: formatter.format(request.source, request.options || undefined) });
    } else if (request.mode === 'format_range') {
      const range = request.range;
      if (!range || !Number.isInteger(range.startUtf16) || !Number.isInteger(range.endUtf16)
        || range.startUtf16 < 0 || range.endUtf16 < range.startUtf16) {
        const error = new Error('format_range requires {startUtf16, endUtf16} with 0 <= start <= end');
        error.name = 'FormatterConfigError';
        throw error;
      }
      reply({ result: formatter.formatRange(request.source, range, request.options || undefined) });
    } else if (request.mode === 'check') {
      reply({ result: formatter.check(request.source, request.options || undefined) });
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
