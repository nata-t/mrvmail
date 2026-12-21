use rusqlite::Row;
use rusqlite::types::{FromSqlError, Type};

/// Reads a text column through `parse`, failing the row on an unknown value
/// instead of guessing one.
pub(super) fn text_column<T>(
    row: &Row<'_>,
    index: usize,
    parse: fn(&str) -> Option<T>,
) -> rusqlite::Result<T> {
    let text: String = row.get(index)?;
    parse(&text).ok_or_else(|| {
        let error = FromSqlError::Other(format!("unknown value {text:?}").into());
        rusqlite::Error::FromSqlConversionFailure(index, Type::Text, Box::new(error))
    })
}
