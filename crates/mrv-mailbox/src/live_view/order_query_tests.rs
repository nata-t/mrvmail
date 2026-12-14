use mrv_types::{FolderId, ViewSpec};

use super::*;

const SORTS: [SortColumn; 6] = [
    SortColumn::Date,
    SortColumn::Subject,
    SortColumn::Sender,
    SortColumn::Recipients,
    SortColumn::ReadFlag,
    SortColumn::MarkedFlag,
];
const GROUPINGS: [Grouping; 3] = [
    Grouping::Unthreaded,
    Grouping::Threaded,
    Grouping::GroupedBySort,
];

fn all_queries() -> Vec<String> {
    let filter = ViewFilter::from_spec(&ViewSpec::Folder(FolderId(1))).unwrap();
    let mut out = Vec::new();
    for grouping in GROUPINGS {
        for sort in SORTS {
            let options = ViewOptions {
                sort,
                descending: sort == SortColumn::Date,
                grouping,
            };
            out.push(format!(
                "{grouping:?} / {sort:?}\n{}",
                key_query(&filter, &options).0
            ));
        }
    }
    out
}

#[test]
fn key_queries_for_every_sort_and_grouping() {
    insta::assert_snapshot!(all_queries().join("\n\n"));
}

#[test]
fn every_key_query_is_valid_sql() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("db.sqlite");
    drop(mrv_store::Store::open(&path, "test").unwrap());
    let conn = mrv_store::open_database(&path).unwrap();
    mrv_store::register_locale_collation(&conn).unwrap();
    let filter = ViewFilter::from_spec(&ViewSpec::Folder(FolderId(1))).unwrap();
    for grouping in GROUPINGS {
        for sort in SORTS {
            let (sql, _) = key_query(
                &filter,
                &ViewOptions {
                    sort,
                    descending: false,
                    grouping,
                },
            );
            assert!(conn.prepare(&sql).is_ok(), "{sql}");
        }
    }
}
