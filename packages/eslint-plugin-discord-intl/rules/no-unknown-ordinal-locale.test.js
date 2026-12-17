const { RuleTester } = require('eslint');
const { NoUnknownOrdinalLocale } = require('./native-rules');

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

ruleTester.run('no-unknown-ordinal-locale', NoUnknownOrdinalLocale, {
  valid: [
    {
      name: 'definitions locale with ordinal rules',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, selectordinal, one {#st} other {#th}}' }`),
    },
  ],
  invalid: [],
});

console.log('All tests passed!');
