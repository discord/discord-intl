// These run against the compiled output:
//   pnpm --filter @discord/intl-ast --filter @discord/intl build && node --test packages/intl/test/*.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import loaderModule from '../dist/message-loader.js';

const { MessageLoader } = loaderModule;

async function makeLoader(key) {
  const loader = new MessageLoader({ 'en-US': async () => ({ default: { [key]: [key] } }) }, 'en-US');
  await loader.waitForDefaultLocale();
  return loader;
}

test('fallbackWith rejects circular chains', async () => {
  const [a, b, c] = await Promise.all(['a', 'b', 'c'].map(makeLoader));

  assert.throws(() => a.fallbackWith(a), /circular chain/);

  a.fallbackWith(b);
  assert.throws(() => b.fallbackWith(a), /circular chain/);

  b.fallbackWith(c);
  assert.throws(() => c.fallbackWith(a), /circular chain/);

  // None of the rejected calls changed the existing chain.
  assert.equal(a.get('c', 'en-US').reserialize(), 'c');
  assert.equal(a.get('missing', 'en-US'), c.fallbackMessage);
});

test('fallbackWith detects cycles through a loader that is shared by multiple chains', async () => {
  const [a, b, shared] = await Promise.all(['a', 'b', 'shared'].map(makeLoader));

  a.fallbackWith(shared);
  b.fallbackWith(shared);
  // Setting the same fallback again is redundant, but not circular.
  a.fallbackWith(shared);

  assert.throws(() => shared.fallbackWith(a), /circular chain/);
  assert.throws(() => shared.fallbackWith(b), /circular chain/);
});
