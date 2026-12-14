use mrv_types::{Grouping, SortColumn, ViewOptions};
use rusqlite::types::Value;

use super::ViewFilter;

// ANCHOR: sort_expression
/// The value a sort column orders by, as in `LiveView::SelectMessages`. The
/// read and starred sorts use Thunderbird's tricks: `flags & 1` puts unread
/// (0) first in ascending order, and `~flags & 4` puts starred (0) first.
fn sort_expression(column: SortColumn) -> &'static str {
    match column {
        SortColumn::Date => "m.date",
        SortColumn::Subject => "m.subject_key COLLATE locale",
        SortColumn::Sender => "coalesce(m.sender_name, m.sender) COLLATE locale",
        SortColumn::Recipients => "m.recipients COLLATE locale",
        SortColumn::ReadFlag => "m.flags & 1",
        SortColumn::MarkedFlag => "~m.flags & 4",
    }
}
// ANCHOR_END: sort_expression

// ANCHOR: key_query
/// The query that lists a view's rows in order, as two columns: the row key
/// and the value it sorts or groups by.
///
/// - Unthreaded: message IDs, ordered by the sort column, then `id`.
/// - Grouped by sort: the same, but within a subject, sender or recipients
///   group the newest message comes first, as `SelectMessagesInGroup` orders
///   it. Grouping adds headers in Rust (dates go into "Today", "Yesterday",
///   … buckets), so the query only orders.
/// - Threaded: thread IDs. As in Panorama, `GROUP BY thread_id` with
///   `max(m.date)` makes SQLite take the other columns from each thread's
///   newest message, so a thread sorts by its newest message, and a fourth
///   column gives that message's ID for the thread row.
#[must_use]
pub fn key_query(filter: &ViewFilter, options: &ViewOptions) -> (String, Vec<Value>) {
    let (clause, params) = filter.sql_clause();
    let direction = if options.descending { "DESC" } else { "ASC" };
    let sort = sort_expression(options.sort);
    let tie = match (options.grouping, options.sort) {
        (Grouping::GroupedBySort, column) if column != SortColumn::Date => {
            "m.date DESC, m.id DESC".to_owned()
        }
        _ => format!("m.id {direction}"),
    };
    let sql = match options.grouping {
        Grouping::Unthreaded | Grouping::GroupedBySort => {
            format!(
                "SELECT m.id, {sort} FROM messages m WHERE {clause} ORDER BY {sort} {direction}, {tie}"
            )
        }
        Grouping::Threaded => format!(
            "SELECT m.thread_id, {sort}, max(m.date), m.id FROM messages m WHERE {clause} \
             GROUP BY m.thread_id ORDER BY {sort} {direction}, m.thread_id {direction}"
        ),
    };
    (sql, params)
}
// ANCHOR_END: key_query

#[cfg(test)]
#[path = "order_query_tests.rs"]
mod tests;
