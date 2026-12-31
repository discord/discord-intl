const { isMessageDefinitionsFile } = require('@discord/intl-message-database');

module.exports = /** @type {import('eslint').Rule.RuleModule} */ ({
  meta: {
    type: 'problem',
    docs: {
      description:
        'Require a direct defineMessages call in the default export of a definitions file.',
      category: 'Correctness',
    },
    schema: [],
    messages: {
      directDefinition:
        'Message definitions must default-export a direct call to defineMessages imported by name from @discord/intl, with an inline object.',
    },
  },
  create(context) {
    if (!isMessageDefinitionsFile(context.filename)) return {};

    const markers = new Set();

    /** @param {import('estree').Identifier | import('estree').Literal | null | undefined} name */
    function moduleName(name) {
      return name?.type === 'Identifier' ? name.name : name?.value;
    }

    function report(node) {
      context.report({ node, messageId: 'directDefinition' });
    }

    return {
      ImportDeclaration(node) {
        if (node.source.value !== '@discord/intl') return;

        for (const specifier of node.specifiers) {
          if (
            specifier.type === 'ImportSpecifier' &&
            moduleName(specifier.imported) === 'defineMessages'
          ) {
            markers.add(specifier.local.name);
          }
        }
      },
      ExportDefaultDeclaration(node) {
        const declaration = node.declaration;
        if (
          declaration.type === 'CallExpression' &&
          declaration.callee.type === 'Identifier' &&
          markers.has(declaration.callee.name) &&
          declaration.arguments[0]?.type === 'ObjectExpression'
        ) {
          return;
        }

        report(node);
      },
      ExportNamedDeclaration(node) {
        if (node.specifiers.some((specifier) => moduleName(specifier.exported) === 'default')) {
          report(node);
        }
      },
      ExportAllDeclaration(node) {
        if (moduleName(node.exported) === 'default') report(node);
      },
    };
  },
});
