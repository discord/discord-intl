const { RuleTester } = require('eslint');
const { NoNonCanonicalExactSelectors } = require('./native-rules');

const ruleTester = new RuleTester({
  parserOptions: { ecmaVersion: 2015, sourceType: 'module' },
});

/**
 * @param {string} messages
 */
function defineMessages(messages) {
  return `
    import {defineMessages} from '@discord/intl';

    export default defineMessages(${messages});
  `;
}

ruleTester.run('no-non-canonical-exact-selectors', NoNonCanonicalExactSelectors, {
  valid: [
    {
      name: 'canonical exact selectors',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, plural, =0 {none} =-1 {minus one} other {#}}' }`),
    },
    {
      name: 'select values are not numbers',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, 01 {A} other {B}}' }`),
    },
  ],
  invalid: [
    {
      name: 'leading zero',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, plural, =01 {one} other {#}}' }`),
      errors: [{ message: 'Exact selectors require canonical signed decimal integers' }],
    },
    {
      name: 'negative zero in selectordinal',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, =-0 {zero} other {#th}}' }`),
      errors: 1,
    },
  ],
});

console.log('All tests passed!');
