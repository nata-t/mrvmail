use mrv_store::open_database;

use super::*;

/// The query plan's detail lines for `sql`, with every ID bound.
fn plan(sql: &str, ids: usize) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(mrv_store::Store::open(&path, "test").unwrap());
    let conn = open_database(&path).unwrap();
    let mut stmt = conn.prepare(&format!("EXPLAIN QUERY PLAN {sql}")).unwrap();
    let values = std::iter::once(Value::from(1_i64))
        .chain((0..ids).map(|n| Value::from(format!("{n}@x.test"))));
    let rows = stmt
        .query_map(params_from_iter(values), |r| r.get::<_, String>(3))
        .unwrap();
    rows.map(Result::unwrap).collect()
}

// ANCHOR: plan_test
#[test]
fn connected_threads_reads_references_by_index_however_many_ids() {
    for ids in [1, 2, 10, 39] {
        let detail = plan(&connected_threads_sql(ids, true), ids).join("\n");
        assert!(
            detail.contains("SEARCH r USING INDEX message_references_ref"),
            "{ids} IDs:\n{detail}"
        );
        assert!(
            !detail.contains("SEARCH m USING INDEX") && !detail.contains("SCAN m"),
            "{ids} IDs walk the account's messages:\n{detail}"
        );
    }
}
// ANCHOR_END: plan_test
