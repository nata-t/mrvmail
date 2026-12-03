use serde::Serialize;

/// What the Core status card and `mrv info` show.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, specta::Type)]
pub struct CoreInfo {
    pub version: String,
    pub data_dir: String,
    pub schema_version: u32,
    pub db_size_bytes: u64,
}
