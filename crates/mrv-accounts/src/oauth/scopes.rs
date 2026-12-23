//! `OAuth2` scopes as a set (RFC 6749 §3.3: space-separated, order-free),
//! Thunderbird's `scopeSet` and `combineScopes`.
use std::collections::BTreeSet;
use std::fmt;

/// A set of scope strings; prints space-separated in a stable order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ScopeSet(BTreeSet<String>);

impl ScopeSet {
    /// Parses a space-separated scope string; extra spaces are ignored.
    #[must_use]
    pub fn parse(scopes: &str) -> Self {
        Self(scopes.split_whitespace().map(str::to_owned).collect())
    }

    #[must_use]
    pub fn from_list(scopes: &[&str]) -> Self {
        Self(scopes.iter().map(|scope| (*scope).to_owned()).collect())
    }

    /// Whether every scope in `other` is also here.
    #[must_use]
    pub fn covers(&self, other: &Self) -> bool {
        self.0.is_superset(&other.0)
    }

    #[must_use]
    pub fn contains(&self, scope: &str) -> bool {
        self.0.contains(scope)
    }

    /// Both sets together.
    #[must_use]
    pub fn union(&self, other: &Self) -> Self {
        Self(self.0.union(&other.0).cloned().collect())
    }

    pub fn insert(&mut self, scope: &str) {
        self.0.insert(scope.to_owned());
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Display for ScopeSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let joined: Vec<&str> = self.0.iter().map(String::as_str).collect();
        f.write_str(&joined.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_prints_in_a_stable_order() {
        let scopes = ScopeSet::parse("  b a  b ");
        assert_eq!(scopes.to_string(), "a b");
        assert!(ScopeSet::parse("").is_empty());
    }

    #[test]
    fn covers_is_a_superset_check() {
        let granted = ScopeSet::parse("a b c");
        assert!(granted.covers(&ScopeSet::parse("c a")));
        assert!(!granted.covers(&ScopeSet::parse("a d")));
        assert!(granted.covers(&ScopeSet::default()));
    }

    #[test]
    fn union_combines() {
        let both = ScopeSet::parse("a b").union(&ScopeSet::parse("b c"));
        assert_eq!(both.to_string(), "a b c");
    }
}
