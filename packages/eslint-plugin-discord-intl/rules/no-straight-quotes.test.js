const { RuleTester } = require('eslint');
const { NoStraightQuotes } = require('./native-rules');

const tester = new RuleTester({
  parserOptions: { ecmaVersion: 2015, sourceType: 'module' },
});

function definition(message) {
  return `import {defineMessages} from '@discord/intl';
    export default defineMessages({ A: ${JSON.stringify(message)} });`;
}

tester.run('no-straight-quotes', NoStraightQuotes, {
  valid: [
    { filename: 'en-US.messages.js', code: definition("Don't change ‘this’") },
    { filename: 'en-US.messages.js', code: definition('`echo "hello"`') },
  ],
  invalid: [
    {
      filename: 'en-US.messages.js',
      code: definition('Say "hello"'),
      errors: [{ message: 'Prefer typographic quotation marks in messages' }],
    },
    {
      filename: 'en-US.messages.js',
      code: definition("Say 'hello'"),
      errors: [{ message: 'Prefer typographic quotation marks in messages' }],
    },
  ],
});
