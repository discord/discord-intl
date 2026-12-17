const { RuleTester } = require('eslint');
const { NoMissingSelectOrdinalOther } = require('./native-rules');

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

ruleTester.run('no-missing-select-ordinal-other', NoMissingSelectOrdinalOther, {
  valid: [
    {
      name: 'select with other',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, a {A} other {B}}' }`),
    },
    {
      name: 'selectordinal with other',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, one {#st} other {#th}}' }`),
    },
    {
      name: 'select without other',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, a {A} b {B}}' }`),
    },
  ],
  invalid: [
    {
      name: 'selectordinal without other',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, one {#st} two {#nd}}' }`),
      errors: [{ message: 'Selectordinal expressions require an other arm' }],
    },
    {
      name: 'nested selectordinal without other',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, a {{n, selectordinal, one {#st}}} other {B}}' }`),
      errors: 1,
    },
  ],
});

console.log('All tests passed!');
