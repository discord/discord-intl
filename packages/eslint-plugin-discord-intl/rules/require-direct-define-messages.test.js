const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { Linter, RuleTester } = require('eslint');
const plugin = require('../index');

const ruleName = 'require-direct-define-messages';
const ruleId = '@discord/discord-intl/' + ruleName;
const filename = 'Example.messages.js';
const marker = "import {defineMessages} from '@discord/intl';\n";
const parserOptions = { ecmaVersion: 2022, sourceType: 'module' };
const indirect = [
  "import * as intl from '@discord/intl'; export default intl.defineMessages({HELLO: 'world'});",
  "export default require('@discord/intl').defineMessages({HELLO: 'world'});",
];

// The recommended configuration must diagnose both reported failure modes.
const linter = new Linter();
for (const [name, rule] of Object.entries(plugin.rules)) {
  linter.defineRule('@discord/discord-intl/' + name, rule);
}
const projectDirectory = fs.mkdtempSync(path.join(os.tmpdir(), 'discord-intl-lint-'));
const config = {
  parserOptions,
  rules: plugin.configs.recommended.rules,
  settings: { intl: { projectDirectory } },
};
try {
  for (const code of indirect) {
    const diagnostics = linter.verify(code, config, filename);
    assert.equal(diagnostics.filter((diagnostic) => diagnostic.ruleId === ruleId).length, 1);
  }
  assert.equal(
    linter.verify(marker + "export default defineMessages({HELLO: 'world'});", config, filename)
      .length,
    0,
  );
} finally {
  fs.rmdirSync(projectDirectory);
}

const ruleTester = new RuleTester({ parserOptions });
const error = { messageId: 'directDefinition', type: 'ExportDefaultDeclaration' };

ruleTester.run(ruleName, plugin.rules[ruleName], {
  valid: [
    { filename, code: marker + "export default defineMessages({HELLO: 'world'});" },
    {
      filename,
      code: "import {defineMessages as messages} from '@discord/intl'; export default messages({});",
    },
    {
      filename,
      code: marker + "export const meta = {project: 'example'}; export default defineMessages({});",
    },
    {
      filename,
      code: "import {'defineMessages' as messages} from '@discord/intl'; export default messages({});",
    },
    { filename, code: marker + 'export const meta = {}; export default defineMessages({});' },
    { filename: 'other.js', code: 'export default createSomething({});' },
    { filename: 'other.js', code: indirect[0] },
    { filename: 'other.messages.json', code: 'export default createSomething({});' },
  ],
  invalid: [
    ...indirect.map((code) => ({ filename, code, errors: [error] })),
    {
      filename,
      code: marker + "const messages = defineMessages({HELLO: 'world'}); export default messages;",
      errors: [error],
    },
    {
      filename,
      code: "import {defineMessages} from 'another-package'; export default defineMessages({});",
      errors: [error],
    },
    {
      filename,
      code: marker + 'const definitions = {}; export default defineMessages(definitions);',
      errors: [error],
    },
    { filename, code: marker + 'export default defineMessages();', errors: [error] },
    {
      filename,
      code: 'export default defineMessages({}); ' + marker,
      errors: [error],
    },
    {
      filename,
      code: marker + 'const messages = defineMessages({}); export {messages as default};',
      errors: [{ messageId: 'directDefinition', type: 'ExportNamedDeclaration' }],
    },
    {
      filename,
      code: "export {default} from './other.messages';",
      errors: [{ messageId: 'directDefinition', type: 'ExportNamedDeclaration' }],
    },
    {
      filename,
      code: "export * as default from './other.messages';",
      errors: [{ messageId: 'directDefinition', type: 'ExportAllDeclaration' }],
    },
    {
      filename,
      code: marker + 'export default defineMessages(...[{}]);',
      errors: [error],
    },
    ...['jsx', 'ts', 'tsx'].map((extension) => ({
      filename: 'Example.messages.' + extension,
      code: indirect[0],
      errors: [error],
    })),
  ],
});
