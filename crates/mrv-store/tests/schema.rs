//! Snapshot of the full schema after every migration has run. A change here
//! means a migration changed: add a new migration instead of editing one.
#![allow(clippy::unwrap_used)]

use mrv_store::{Store, open_database};

fn schema_rows(path: &std::path::Path) -> Vec<String> {
    let conn = open_database(path).unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT type, name, tbl_name, sql FROM sqlite_master
             WHERE name NOT LIKE 'sqlite_%' ORDER BY type, name",
        )
        .unwrap();
    stmt.query_map([], |row| {
        let sql: Option<String> = row.get(3)?;
        Ok(format!(
            "{} {} ON {}\n{}",
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            sql.unwrap_or_default()
        ))
    })
    .unwrap()
    .collect::<Result<_, _>>()
    .unwrap()
}

#[tokio::test]
async fn schema_matches_the_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mrvmail.sqlite");
    let store = Store::open(&path, "test").unwrap();
    assert_eq!(store.schema_version().await.unwrap(), 10);
    insta::assert_snapshot!(schema_rows(&path).join("\n\n"));
}

#[test]
fn foreign_keys_hold_after_migrating() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("mrvmail.sqlite");
    Store::open(&path, "test").unwrap();
    let conn = open_database(&path).unwrap();
    let mut stmt = conn.prepare("PRAGMA foreign_key_check").unwrap();
    assert!(!stmt.exists([]).unwrap());
}
