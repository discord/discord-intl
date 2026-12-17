const { RuleTester } = require('eslint');
const { NoInvalidOrdinalSelector } = require('./native-rules');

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

ruleTester.run('no-invalid-ordinal-selector', NoInvalidOrdinalSelector, {
  valid: [
    {
      name: 'ordinal categories of the locale',
      filename: 'en-US.messages.js',
      code: defineMessages(
        `{ A: '{n, selectordinal, one {#st} two {#nd} few {#rd} other {#th}}' }`,
      ),
    },
    {
      name: 'exact selectors',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, =0 {none} other {#th}}' }`),
    },
    {
      name: 'cardinal plurals',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, plural, many {#} other {#}}' }`),
    },
  ],
  invalid: [
    {
      name: 'category outside the locale',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, many {#} other {#th}}' }`),
      errors: [{ message: 'Invalid ordinal selector for the locale' }],
    },
    {
      name: 'several invalid categories',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, zero {#} many {#} other {#th}}' }`),
      errors: 2,
    },
  ],
});

console.log('All tests passed!');
