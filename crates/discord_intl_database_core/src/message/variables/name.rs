use discord_intl_markdown_syntax::{SyntaxToken, TextPointer, TrimKind};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Serialize, Serializer};
use std::borrow::Borrow;
use std::cmp::Ordering;
use std::fmt::{Debug, Display, Formatter};
use std::hash::{Hash, Hasher};
use std::ops::Deref;

/// The name of a variable in a message. A name read from a message points into the source text
/// that the syntax tree of the message already holds, so it is freed with the message.
///
/// Names compare, hash and sort by their text, and a map keyed by names can be looked up with a
/// `&str`.
#[derive(Clone)]
pub struct VariableName(Repr);

#[derive(Clone)]
enum Repr {
    Static(&'static str),
    Text(TextPointer),
}

pub type VariableNameMap<Value> = FxHashMap<VariableName, Value>;
pub type VariableNameSet = FxHashSet<VariableName>;

impl VariableName {
    /// A name for text that lives for the whole program, such as the builtin `$b`.
    pub const fn from_static(name: &'static str) -> Self {
        Self(Repr::Static(name))
    }

    /// The name that `token` spells, without its trivia.
    pub fn from_token(token: &SyntaxToken) -> Self {
        Self(Repr::Text(token.trimmed_text_pointer(TrimKind::TrimAll)))
    }

    pub fn as_str(&self) -> &str {
        match &self.0 {
            Repr::Static(name) => name,
            Repr::Text(pointer) => pointer.as_str(),
        }
    }
}

impl From<&str> for VariableName {
    /// Copies `name`. Prefer [VariableName::from_token] for names read from a syntax tree.
    fn from(name: &str) -> Self {
        Self(Repr::Text(TextPointer::from_str(name)))
    }
}

impl From<&String> for VariableName {
    fn from(name: &String) -> Self {
        Self::from(name.as_str())
    }
}

impl From<String> for VariableName {
    fn from(name: String) -> Self {
        Self(Repr::Text(TextPointer::from(name.into_boxed_str())))
    }
}

impl From<TextPointer> for VariableName {
    fn from(pointer: TextPointer) -> Self {
        Self(Repr::Text(pointer))
    }
}

impl Deref for VariableName {
    type Target = str;

    fn deref(&self) -> &str {
        self.as_str()
    }
}

impl AsRef<str> for VariableName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl Borrow<str> for VariableName {
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

impl PartialEq for VariableName {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl Eq for VariableName {}

impl PartialEq<str> for VariableName {
    fn eq(&self, other: &str) -> bool {
        self.as_str() == other
    }
}

impl PartialEq<&str> for VariableName {
    fn eq(&self, other: &&str) -> bool {
        self.as_str() == *other
    }
}

impl Hash for VariableName {
    // Hashes the same as `str` so that `Borrow<str>` lookups find the name.
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_str().hash(state)
    }
}

impl PartialOrd for VariableName {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VariableName {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Display for VariableName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(self.as_str(), f)
    }
}

impl Debug for VariableName {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Debug::fmt(self.as_str(), f)
    }
}

impl Serialize for VariableName {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_with_the_same_text_are_equal() {
        let source = TextPointer::from_str("{count} items");
        let from_text = VariableName::from(source.substr(1..6));
        assert_eq!(from_text, VariableName::from("count"));
        assert_eq!(from_text, VariableName::from_static("count"));

        let mut map = VariableNameMap::default();
        map.insert(from_text, 1);
        assert_eq!(map.get("count"), Some(&1));
    }
}
