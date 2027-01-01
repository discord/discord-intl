const { traverseAndReportMatchingNativeValidations } = require('../lib/native-validation');

/** @import {Rule} from 'eslint' */
/**
 * @typedef NativeRuleDefinition
 * @property {string} diagnosticName
 * @property {Rule.RuleMetaData} meta
 */

/**
 * @param {NativeRuleDefinition} definition
 * @returns {Rule.RuleModule}
 */
function createNativeRule(definition) {
  return {
    meta: definition.meta,
    create(context) {
      return traverseAndReportMatchingNativeValidations(
        context,
        (diagnostic) => diagnostic.name === definition.diagnosticName,
      );
    },
  };
}

const NoAvoidableExactPlurals = createNativeRule({
  diagnosticName: 'NoAvoidableExactPlurals',
  meta: {
    fixable: 'code',
    docs: {
      description:
        'Disallow `=0` and `=1` plural selectors unless necessary, and replace `0` and `1` values with `#` of them.',
      category: 'Best Practices',
    },
  },
});
const NoDuplicateMessageKeys = createNativeRule({
  diagnosticName: 'Processing::AlreadyDefined',
  meta: {
    fixable: 'code',
    type: 'problem',
    docs: {
      description: 'Prevent message keys from being repeated across the entire database.',
      category: 'Correctness',
    },
  },
});
const NoInvalidPluralSelector = createNativeRule({
  diagnosticName: 'NoInvalidPluralSelector',
  meta: {
    fixable: 'code',
    type: 'problem',
    docs: {
      description: 'Disallow plural selectors that are not valid in the locale of the message',
      category: 'Correctness',
    },
  },
});
const NoNonExhaustivePlurals = createNativeRule({
  diagnosticName: 'NoNonExhaustivePlurals',
  meta: {
    fixable: 'code',
    type: 'problem',
    docs: {
      description: 'Enforce using `select` rather than `plural` when only exact selectors are used',
      category: 'Correctness',
    },
  },
});
const NoMissingPluralOther = createNativeRule({
  diagnosticName: 'NoMissingPluralOther',
  meta: {
    hasSuggestions: false,
    docs: {
      description:
        'Require that `plural` ICU expressions have an `other` selector to capture all possible cases',
      category: 'Correctness',
    },
  },
});
const NoRepeatedPluralNames = createNativeRule({
  diagnosticName: 'NoRepeatedPluralNames',
  meta: {
    fixable: 'code',
    hasSuggestions: false,
    docs: {
      description: 'Disallow whitespace at the beginning and end of intl messages',
      category: 'Best Practices',
    },
  },
});
const NoRepeatedPluralOptions = createNativeRule({
  diagnosticName: 'NoRepeatedPluralOptions',
  meta: {
    fixable: 'code',
    docs: {
      description: 'Disallow whitespace at the beginning and end of intl messages',
      category: 'Best Practices',
    },
  },
});
const NoTrimmableWhitespace = createNativeRule({
  diagnosticName: 'NoTrimmableWhitespace',
  meta: {
    fixable: 'code',
    hasSuggestions: true,
    docs: {
      description: 'Disallow whitespace at the beginning and end of intl messages',
      category: 'Best Practices',
    },
  },
});
const NoUnicodeVariableNames = createNativeRule({
  diagnosticName: 'NoUnicodeVariableNames',
  meta: {
    fixable: 'code',
    docs: {
      description: 'Disallow whitespace at the beginning and end of intl messages',
      category: 'Best Practices',
    },
  },
});
const NoUnnecessaryPlural = createNativeRule({
  diagnosticName: 'NoUnnecessaryPlural',
  meta: {
    fixable: 'code',
    docs: {
      description: 'Avoid plurals and select expressions where all branches are identical',
      category: 'Best Practices',
    },
  },
});
const NoStraightQuotes = createNativeRule({
  diagnosticName: 'NoStraightQuotes',
  meta: {
    type: 'suggestion',
    docs: {
      description: 'Prefer typographic quotation marks in translated text',
      category: 'Best Practices',
    },
  },
});
const NoUnsafeVariableSyntax = createNativeRule({
  diagnosticName: 'NoUnsafeVariableSyntax',
  meta: {
    fixable: 'code',
    docs: {
      description: 'Disallow the obsoleted "unsafe variable" syntax (`!!{}!!`)',
      category: 'Best Practices',
    },
  },
});
const NoVariableTypeMismatches = createNativeRule({
  diagnosticName: 'NoVariableTypeMismatches',
  meta: {
    fixable: 'code',
    docs: {
      description:
        'Disallow variable type changes between source and translation strings',
      category: 'Correctness',
    },
  },
});

const NoUnescapedIcuBraces = createNativeRule({
  diagnosticName: 'NoUnescapedIcuBraces',
  meta: {
    type: 'problem',
    docs: {
      description:
        'Disallow braces that fail to parse as an ICU expression, which render as literal text',
      category: 'Correctness',
    },
  },
});
const NoMissingSelectOrdinalOther = createNativeRule({
  diagnosticName: 'NoMissingSelectOrdinalOther',
  meta: {
    type: 'problem',
    docs: {
      description: 'Require that `selectordinal` ICU expressions have an `other` selector',
      category: 'Correctness',
    },
  },
});
const NoRepeatedSelectOptions = createNativeRule({
  diagnosticName: 'NoRepeatedSelectOptions',
  meta: {
    type: 'problem',
    docs: {
      description:
        'Disallow selectors that repeat an earlier selector in `select` and `selectordinal` expressions',
      category: 'Correctness',
    },
  },
});
const NoInvalidOrdinalSelector = createNativeRule({
  diagnosticName: 'NoInvalidOrdinalSelector',
  meta: {
    type: 'problem',
    docs: {
      description:
        'Disallow `selectordinal` selectors that are not ordinal categories in the locale of the message',
      category: 'Correctness',
    },
  },
});
const NoUnknownOrdinalLocale = createNativeRule({
  diagnosticName: 'NoUnknownOrdinalLocale',
  meta: {
    type: 'problem',
    docs: {
      description:
        'Report `selectordinal` selectors in locales without known ordinal rules, since they cannot be checked',
      category: 'Correctness',
    },
  },
});
const NoNonCanonicalExactSelectors = createNativeRule({
  diagnosticName: 'NoNonCanonicalExactSelectors',
  meta: {
    type: 'problem',
    docs: {
      description: 'Require exact selectors such as `=1` to be written as canonical integers',
      category: 'Correctness',
    },
  },
});

module.exports = {
  NoAvoidableExactPlurals,
  NoDuplicateMessageKeys,
  NoInvalidPluralSelector,
  NoNonExhaustivePlurals,
  NoMissingPluralOther,
  NoRepeatedPluralNames,
  NoRepeatedPluralOptions,
  NoTrimmableWhitespace,
  NoUnicodeVariableNames,
  NoUnnecessaryPlural,
  NoUnsafeVariableSyntax,
  NoStraightQuotes,
  NoVariableTypeMismatches,
  NoUnescapedIcuBraces,
  NoMissingSelectOrdinalOther,
  NoRepeatedSelectOptions,
  NoInvalidOrdinalSelector,
  NoUnknownOrdinalLocale,
  NoNonCanonicalExactSelectors,
  createNativeRule,
};
