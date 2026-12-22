use serde::{Deserialize, Serialize};

/// Declares a row ID: a newtype over SQLite's `INTEGER PRIMARY KEY` that
/// serializes as a plain number, so the UI sees `42`, not `{ "0": 42 }`.
macro_rules! id_type {
    ($name:ident) => {
        #[derive(
            Debug,
            Clone,
            Copy,
            PartialEq,
            Eq,
            Hash,
            PartialOrd,
            Ord,
            Serialize,
            Deserialize,
            specta::Type,
        )]
        pub struct $name(pub i64);
    };
}

id_type!(AccountId);
id_type!(FolderId);
id_type!(MessageId);
id_type!(ThreadId);
id_type!(JobId);
id_type!(TagId);
id_type!(ServerId);
id_type!(IdentityId);
// SetupId names an account setup in progress; it is not a row, setups live in memory.
id_type!(SetupId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_serialize_as_plain_numbers() {
        assert_eq!(serde_json::to_string(&AccountId(42)).unwrap(), "42");
        assert_eq!(serde_json::to_string(&MessageId(-1)).unwrap(), "-1");
    }

    #[test]
    fn ids_deserialize_from_plain_numbers() {
        let id: FolderId = serde_json::from_str("7").unwrap();
        assert_eq!(id, FolderId(7));
    }

    #[test]
    fn ids_hash_and_compare_by_value() {
        let ids = [ThreadId(1), ThreadId(1), ThreadId(2)];
        let unique: std::collections::HashSet<_> = ids.into_iter().collect();
        assert_eq!(unique.len(), 2);
        assert_eq!(JobId(3).0, 3);
    }
}
