use std::cmp::Ordering;

use rusqlite::Connection;
use unicode_normalization::UnicodeNormalization;

use crate::StoreError;

// ANCHOR: locale_collation
/// Registers `COLLATE locale`, the name Panorama's queries use (mozStorage
/// backs it with ICU). Ours is simpler: compare the NFC forms case-folded,
/// then break ties on the NFC forms themselves so the order is total.
/// TODO(phase-31.4): language-aware collation.
///
/// # Errors
///
/// [`StoreError::Sqlite`] if SQLite rejects the collation.
pub fn register_locale_collation(conn: &Connection) -> Result<(), StoreError> {
    Ok(conn.create_collation("locale", compare_locale)?)
}

/// The comparison behind `COLLATE locale`. It works on iterators, so sorting
/// 500,000 subjects allocates nothing per comparison.
#[must_use]
pub fn compare_locale(a: &str, b: &str) -> Ordering {
    if a.is_ascii() && b.is_ascii() {
        let folded = a
            .bytes()
            .map(|c| c.to_ascii_lowercase())
            .cmp(b.bytes().map(|c| c.to_ascii_lowercase()));
        return folded.then_with(|| a.cmp(b));
    }
    let folded = a
        .nfc()
        .flat_map(char::to_lowercase)
        .cmp(b.nfc().flat_map(char::to_lowercase));
    folded.then_with(|| a.nfc().cmp(b.nfc()))
}
// ANCHOR_END: locale_collation

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_case_first() {
        assert_eq!(compare_locale("apple", "Banana"), Ordering::Less);
        assert_eq!(compare_locale("Zeta", "alpha"), Ordering::Greater);
    }

    #[test]
    fn breaks_case_ties_so_the_order_is_total() {
        assert_eq!(compare_locale("Apple", "apple"), Ordering::Less);
        assert_eq!(compare_locale("apple", "apple"), Ordering::Equal);
    }

    #[test]
    fn composed_and_decomposed_forms_are_equal() {
        assert_eq!(
            compare_locale("d\u{e9}j\u{e0}", "de\u{301}ja\u{300}"),
            Ordering::Equal
        );
    }

    #[test]
    fn non_ascii_folds_case() {
        assert_eq!(compare_locale("\u{c9}cole", "\u{e9}cole"), Ordering::Less);
        assert_eq!(compare_locale("\u{e9}cole", "\u{c9}tude"), Ordering::Less);
    }

    #[test]
    fn works_in_sql() {
        let conn = Connection::open_in_memory().unwrap();
        register_locale_collation(&conn).unwrap();
        conn.execute_batch(
            "CREATE TABLE t (s TEXT); INSERT INTO t VALUES ('b'), ('A'), ('a'), ('C');",
        )
        .unwrap();
        let mut stmt = conn
            .prepare("SELECT s FROM t ORDER BY s COLLATE locale")
            .unwrap();
        let rows: Vec<String> = stmt
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(rows, ["A", "a", "b", "C"]);
    }
}
