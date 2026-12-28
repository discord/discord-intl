const { RuleTester } = require('eslint');
const { NoRepeatedSelectOptions } = require('./native-rules');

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

ruleTester.run('no-repeated-select-options', NoRepeatedSelectOptions, {
  valid: [
    {
      name: 'distinct selectors',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, a {A} b {B} other {C}}' }`),
    },
  ],
  invalid: [
    {
      name: 'repeated select value',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{kind, select, a {A} a {B} other {C}}' }`),
      errors: [{ message: 'Duplicate selector a' }],
    },
    {
      name: 'repeated ordinal selector',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, one {#st} one {#} other {#th}}' }`),
      errors: 1,
    },
    {
      name: 'defineMessages is not the first import',
      filename: 'en-US.messages.js',
      code: `
        import { LINK } from './constants';
        import { defineMessages } from '@discord/intl';

        export default defineMessages({ A: '{kind, select, a {A} a {B} other {C}}' });
      `,
      errors: [{ message: 'Duplicate selector a' }],
    },
  ],
});

console.log('All tests passed!');
