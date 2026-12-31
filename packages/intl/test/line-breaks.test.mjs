// These run against the compiled output:
//   pnpm --filter @discord/intl-ast --filter @discord/intl build && node --test packages/intl/test/*.test.mjs
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';
import test from 'node:test';
import intlPackage from '../dist/index.js';

// Importing the package would resolve to its TypeScript source.
const { hydrateFormatJsAst } = createRequire(import.meta.url)('@discord/intl-ast');
const {
  IntlManager,
  InternalIntlMessage,
  astFormatter,
  makeReactFormatter,
  markdownFormatter,
  reactFormatter,
  stringFormatter,
} = intlPackage;

// The compiled form of "Hello **{name}**\\\nBye"
const makeAst = () => ['Hello ', [8, '$b', [[1, 'name']]], [8, '$br'], 'Bye'];
const values = { name: 'you' };

function getMessage(ast = makeAst()) {
  const message = new InternalIntlMessage(ast, 'en-US');
  return () => message;
}

const intl = new IntlManager({}).withFormatters({
  format: reactFormatter,
  formatToParts: astFormatter,
  formatToPlainString: stringFormatter,
  formatToMarkdownString: markdownFormatter,
});

test('hard line breaks are formatted as text', () => {
  assert.equal(intl.formatToPlainString(getMessage(), values), 'Hello you\nBye');
  assert.equal(intl.formatToMarkdownString(getMessage(), values), 'Hello **you**\\\nBye');
  assert.equal(intl.reserialize(getMessage()), 'Hello **{name}**\\\nBye');
});

test('hard line breaks are formatted as AST nodes', () => {
  assert.deepEqual(intl.formatToParts(getMessage(), values), [
    { type: 'text', content: 'Hello ' },
    { type: 'strong', content: [{ type: 'text', content: 'you' }] },
    { type: 'br', content: [] },
    { type: 'text', content: 'Bye' },
  ]);
});

test('hard line breaks are formatted as React elements', () => {
  const result = intl.format(getMessage(), values);
  assert.deepEqual(
    result.map((part) => part.type ?? part),
    ['Hello ', 'strong', 'br', 'Bye'],
  );

  // Custom elements that don't include `$br` use the default.
  const custom = intl.makeFormatFunction(makeReactFormatter({ $b: () => 'bold' }));
  assert.deepEqual(
    custom(getMessage(), values).map((part) => part.type ?? part),
    ['Hello ', 'bold', 'br', 'Bye'],
  );
});

test('tags without children or control can be converted to and from FormatJS nodes', () => {
  const full = hydrateFormatJsAst(makeAst());
  assert.deepEqual(full[2], { type: 8, value: '$br', children: [], control: undefined });
  assert.equal(intl.formatToPlainString(getMessage(full), values), 'Hello you\nBye');
});
