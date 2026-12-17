use crate::diagnostic::TextRange;
use discord_intl_database_core::MessageValue;
use discord_intl_markdown::{
    Autolink, ClickHandlerLinkDestination, DynamicLinkDestination, HookName, StaticLinkDestination,
    Visit, VisitWith,
};
use discord_intl_markdown_syntax::Syntax;
use std::collections::BTreeMap;

/// The hook names and link destinations of `message` as written, keyed by syntax kind and text,
/// with the span of the last one.
pub(crate) fn hooks_and_links(message: &MessageValue) -> BTreeMap<(String, String), TextRange> {
    let mut collector = HooksAndLinks {
        text: &message.raw,
        found: BTreeMap::new(),
    };
    message.parsed.visit_with(&mut collector);
    collector.found
}

struct HooksAndLinks<'a> {
    text: &'a str,
    found: BTreeMap<(String, String), TextRange>,
}

impl HooksAndLinks<'_> {
    fn add(&mut self, node: &impl Syntax) {
        let node = node.syntax();
        let span = node.source_position();
        let raw = self.text.get(span.0..span.1).unwrap_or_default();
        self.found
            .insert((format!("{:?}", node.kind()), raw.to_owned()), span);
    }
}

impl Visit for HooksAndLinks<'_> {
    fn visit_hook_name(&mut self, node: &HookName) {
        self.add(node);
        node.visit_children_with(self);
    }

    fn visit_click_handler_link_destination(&mut self, node: &ClickHandlerLinkDestination) {
        self.add(node);
        node.visit_children_with(self);
    }

    fn visit_static_link_destination(&mut self, node: &StaticLinkDestination) {
        self.add(node);
        node.visit_children_with(self);
    }

    fn visit_dynamic_link_destination(&mut self, node: &DynamicLinkDestination) {
        self.add(node);
        node.visit_children_with(self);
    }

    fn visit_autolink(&mut self, node: &Autolink) {
        self.add(node);
        node.visit_children_with(self);
    }
}
