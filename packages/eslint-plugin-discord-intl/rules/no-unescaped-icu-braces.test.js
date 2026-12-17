const { RuleTester } = require('eslint');
const { NoUnescapedIcuBraces } = require('./native-rules');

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

ruleTester.run('no-unescaped-icu-braces', NoUnescapedIcuBraces, {
  valid: [
    {
      name: 'variables',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: 'Hello {name}' }`),
    },
    {
      name: 'escaped braces',
      filename: 'en-US.messages.js',
      code: defineMessages(String.raw`{ A: 'Literal \{name\}' }`),
    },
    {
      name: 'code spans',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: 'Type \`{\` to start' }`),
    },
    {
      name: 'plural with nested variable',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{n, plural, one {one} other {{name}}}' }`),
    },
  ],
  invalid: [
    {
      name: 'unclosed variable',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: 'Hello {name' }`),
      errors: [{ message: 'Unparsed ICU delimiter; escape literal braces with a backslash' }],
    },
    {
      name: 'unknown format',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: '{name, unknown}' }`),
      errors: 2,
    },
    {
      name: 'stray closing brace',
      filename: 'en-US.messages.js',
      code: defineMessages(`{ A: 'a } b', B: 'valid' }`),
      errors: 1,
    },
  ],
});

console.log('All tests passed!');
