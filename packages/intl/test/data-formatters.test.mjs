// These run against the compiled output:
//   pnpm --filter @discord/intl-ast --filter @discord/intl build && node --test packages/intl/test/*.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import formattersModule from '../dist/data-formatters/index.js';
import configModule from '../dist/data-formatters/config.js';

const { makeDataFormatters } = formattersModule;
const { DEFAULT_FORMAT_CONFIG } = configModule;

test('formatDuration resolves named formats from the duration config', (t) => {
  // `Intl.DurationFormat` is not available everywhere yet, and only the options matter here.
  const original = Intl.DurationFormat;
  t.after(() => {
    Intl.DurationFormat = original;
  });
  Intl.DurationFormat = class {
    constructor(_locales, options) {
      this.options = options;
    }
    format() {
      return JSON.stringify({ style: this.options.style, hour: this.options.hour });
    }
  };

  const formatters = makeDataFormatters(['en-US'], {
    ...DEFAULT_FORMAT_CONFIG,
    duration: { short: { style: 'narrow' } },
  });
  assert.equal(formatters.formatDuration({ hours: 1 }, { format: 'short' }), '{"style":"narrow"}');
});
