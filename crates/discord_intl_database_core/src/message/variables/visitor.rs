use super::{MessageVariableType, MessageVariables, VariableName};
use discord_intl_markdown::{
    AnyCodeBlock, AnyHeading, ClickHandlerLinkDestination, CodeSpan, Emphasis, Hook, Icu, IcuDate,
    IcuNumber, IcuPlaceholder, IcuPlural, IcuPound, IcuSelect, IcuSelectOrdinal, IcuTime, Link,
    Paragraph, Strikethrough, Strong, SyntaxKind, TextSpan, ThematicBreak, Visit, VisitWith,
};
use discord_intl_markdown_macros::header_tag_lookup_map;
use discord_intl_markdown_syntax::{Syntax, SyntaxToken};

pub struct MessageVariablesVisitor {
    variables: MessageVariables,
    plural_name_stack: Vec<SyntaxToken>,
}

impl MessageVariablesVisitor {
    pub fn new() -> Self {
        Self {
            variables: MessageVariables::new(),
            plural_name_stack: vec![],
        }
    }

    pub fn into_variables(self) -> MessageVariables {
        self.variables
    }

    fn add_builtin(&mut self, name: &'static str, kind: MessageVariableType) {
        self.variables
            .add_instance(VariableName::from_static(name), kind, true, None);
    }
}

header_tag_lookup_map!(HEADER_VARIABLE_NAMES, get_header_variable_name, "${}");

impl Visit for MessageVariablesVisitor {
    fn visit_paragraph(&mut self, node: &Paragraph) {
        self.add_builtin("$p", MessageVariableType::HookFunction);
        node.visit_children_with(self);
    }

    fn visit_thematic_break(&mut self, _: &ThematicBreak) {
        self.add_builtin("$hr", MessageVariableType::HookFunction);
    }

    fn visit_any_heading(&mut self, heading: &AnyHeading) {
        let heading_tag = get_header_variable_name(heading.level());
        self.add_builtin(heading_tag, MessageVariableType::HookFunction);
        heading.visit_children_with(self);
    }

    fn visit_any_code_block(&mut self, _code_block: &AnyCodeBlock) {
        // This presumes that code blocks can't contain variables, which _should_ always be true
        self.add_builtin("$codeBlock", MessageVariableType::HookFunction);
    }

    fn visit_text_span(&mut self, node: &TextSpan) {
        for child in node.children() {
            if matches!(
                child.kind(),
                SyntaxKind::HARD_LINE_ENDING | SyntaxKind::BACKSLASH_BREAK
            ) {
                self.add_builtin("$br", MessageVariableType::HookFunction);
            }
        }
    }

    fn visit_emphasis(&mut self, node: &Emphasis) {
        self.add_builtin("$i", MessageVariableType::HookFunction);
        node.visit_children_with(self);
    }

    fn visit_strong(&mut self, node: &Strong) {
        self.add_builtin("$b", MessageVariableType::HookFunction);
        node.visit_children_with(self);
    }

    fn visit_link(&mut self, link: &Link) {
        // Links themselves are builtins, since they define the handling of the link tag itself,
        // while the destination or content may still contain user-defined variables.
        self.add_builtin("$link", MessageVariableType::LinkFunction);
        link.visit_children_with(self);
    }

    fn visit_code_span(&mut self, _node: &CodeSpan) {
        self.add_builtin("$code", MessageVariableType::HookFunction);
    }

    fn visit_hook(&mut self, hook: &Hook) {
        let name = hook.name().name_token();
        self.variables.add_instance(
            VariableName::from_token(&name),
            MessageVariableType::HookFunction,
            // Hooks are always user-defined.
            false,
            Some(name.span()),
        );
        hook.visit_children_with(self);
    }

    fn visit_strikethrough(&mut self, node: &Strikethrough) {
        self.add_builtin("$del", MessageVariableType::HookFunction);
        node.visit_children_with(self);
    }

    fn visit_icu(&mut self, node: &Icu) {
        let ident = node.ident_token();
        let ident = ident.text();
        node.visit_children_with(self);
        if !self.variables.has_key(ident) {
            let icu_kind = node.value().syntax().kind();
            unreachable!("MessageVariablesVisitor passed over an ICU block for `{}` (kind: {:?}) without adding it as a variable instance", ident, icu_kind);
        }
    }

    fn visit_icu_pound(&mut self, node: &IcuPound) {
        let Some(plural_name) = self.plural_name_stack.last() else {
            unreachable!("Encountered IcuPound without a current plural variable name set.");
        };
        self.variables.add_instance(
            VariableName::from_token(plural_name),
            MessageVariableType::Number,
            false,
            Some(node.hash_token().span()),
        );
    }

    fn visit_click_handler_link_destination(&mut self, node: &ClickHandlerLinkDestination) {
        self.variables.add_instance(
            VariableName::from_token(&node.name_token()),
            MessageVariableType::HandlerFunction,
            false,
            Some(node.name_token().span()),
        );
    }

    fn visit_icu_placeholder(&mut self, placeholder: &IcuPlaceholder) {
        let ident = placeholder.ident_token();
        self.variables.add_instance(
            VariableName::from_token(&ident),
            MessageVariableType::Any,
            false,
            Some(ident.span()),
        );
    }

    fn visit_icu_plural(&mut self, plural: &IcuPlural) {
        let name = plural.ident_token();
        self.variables.add_instance(
            VariableName::from_token(&name),
            MessageVariableType::Plural,
            false,
            Some(name.span()),
        );
        self.plural_name_stack.push(name.clone());
        plural.visit_children_with(self);
        self.plural_name_stack.pop();
    }

    fn visit_icu_select_ordinal(&mut self, node: &IcuSelectOrdinal) {
        let name = node.ident_token();
        self.variables.add_instance(
            VariableName::from_token(&name),
            MessageVariableType::Plural,
            false,
            Some(name.span()),
        );
        self.plural_name_stack.push(name.clone());
        node.visit_children_with(self);
        self.plural_name_stack.pop();
    }

    fn visit_icu_select(&mut self, select: &IcuSelect) {
        let name = select.ident_token();
        let arms = select.arms();
        let mut selectors = vec![];
        let mut numeric_selectors = vec![];
        let mut has_other = false;
        let mut is_all_numeric = true;
        for arm in arms.children() {
            if arm.is_other_selector() {
                has_other = true;
                continue;
            }
            // If the value can be treated as a numeric literal, then it can be added to the
            // type set as a number. e.g., `{count, select, 1 {foo} 2 {bar}}` would yield the
            // enum `1 | 2 | "1" | "2"`, so that messages with these expression can be formatted
            // like `intl.format(message, {count: 1})` or `intl.format(message, {count: "2"})`.
            if let Ok(numeric_selector) = arm.selector_token().text().parse::<usize>() {
                numeric_selectors.push(numeric_selector);
            } else {
                is_all_numeric = false;
                selectors.push(arm.selector_token().text().to_string());
            }
        }

        let kind = if is_all_numeric {
            MessageVariableType::NumericEnum {
                values: numeric_selectors,
                allow_other: has_other,
            }
        } else {
            MessageVariableType::Enum {
                values: selectors,
                allow_other: has_other,
            }
        };

        self.variables.add_instance(
            VariableName::from_token(&name),
            kind,
            false,
            Some(name.span()),
        );
        self.plural_name_stack.push(name.clone());
        select.visit_children_with(self);
        self.plural_name_stack.pop();
    }

    fn visit_icu_date(&mut self, node: &IcuDate) {
        self.variables.add_instance(
            VariableName::from_token(&node.ident_token()),
            MessageVariableType::Date,
            false,
            Some(node.ident_token().span()),
        );
        node.visit_children_with(self);
    }

    fn visit_icu_time(&mut self, node: &IcuTime) {
        self.variables.add_instance(
            VariableName::from_token(&node.ident_token()),
            MessageVariableType::Time,
            false,
            Some(node.ident_token().span()),
        );
        node.visit_children_with(self);
    }

    fn visit_icu_number(&mut self, node: &IcuNumber) {
        self.variables.add_instance(
            VariableName::from_token(&node.ident_token()),
            MessageVariableType::Number,
            false,
            Some(node.ident_token().span()),
        );
        node.visit_children_with(self);
    }
}
