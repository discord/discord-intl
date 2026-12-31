// These run against the compiled output:
//   pnpm --filter @discord/intl-ast --filter @discord/intl build && node --test packages/intl/test/*.test.mjs
import assert from 'node:assert/strict';
import test from 'node:test';
import loaderModule from '../dist/message-loader.js';

const { MessageLoader } = loaderModule;

function makeFlakyLoader() {
  const state = { attempts: 0 };
  const loader = new MessageLoader(
    {
      'en-US': async () => {
        state.attempts += 1;
        if (state.attempts === 1) throw new Error('network error');
        return { default: { abc: ['Hello'] } };
      },
    },
    'en-US',
  );
  return { loader, state };
}

test('a locale can be loaded again after a failed request', async () => {
  const { loader, state } = makeFlakyLoader();

  await assert.rejects(loader.waitForLocaleLoaded('en-US'), /network error/);
  assert.equal(loader.isLocaleLoading('en-US'), false);
  assert.equal(loader.isLocaleLoaded('en-US'), false);

  await loader.waitForLocaleLoaded('en-US');
  assert.equal(state.attempts, 2);
  assert.equal(loader.isLocaleLoaded('en-US'), true);
  assert.equal(loader.get('abc', 'en-US').reserialize(), 'Hello');
});

test('concurrent requests share one import, including its failure', async () => {
  const { loader, state } = makeFlakyLoader();

  const results = await Promise.allSettled([
    loader.waitForLocaleLoaded('en-US'),
    loader.waitForLocaleLoaded('en-US'),
  ]);
  assert.deepEqual(
    results.map((result) => result.status),
    ['rejected', 'rejected'],
  );
  assert.equal(state.attempts, 1);
});
