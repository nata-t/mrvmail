use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

use crate::CoreError;
use crate::config::create_private_dir;

const LOG_DIR: &str = "logs";
const KEEP_DAYS: usize = 7;

/// Keeps the background log writer alive. Logs written after it is dropped are
/// lost, so hold it for the whole run.
pub struct LogGuard {
    _worker: WorkerGuard,
}

/// Writes logs to `<data_dir>/logs/mrvmail.<date>.log`, one file per day, keeping
/// the last week. Debug builds also log to stderr. `RUST_LOG` overrides the
/// default `info` level.
///
/// # Errors
///
/// [`CoreError::DataDir`] if the data folder can't be created, or
/// [`CoreError::Logging`] if logging was already set up in this process.
pub fn init_logging(data_dir: &Path) -> Result<LogGuard, CoreError> {
    let (writer, worker) = tracing_appender::non_blocking(daily_file(data_dir)?);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let file_layer = fmt::layer().with_ansi(false).with_writer(writer);
    let stderr_layer = cfg!(debug_assertions).then(|| fmt::layer().with_writer(std::io::stderr));
    tracing_subscriber::registry()
        .with(filter)
        .with(file_layer)
        .with(stderr_layer)
        .try_init()
        .map_err(|error| CoreError::Logging(error.to_string()))?;
    Ok(LogGuard { _worker: worker })
}

fn daily_file(data_dir: &Path) -> Result<RollingFileAppender, CoreError> {
    // Logs can hold addresses and subjects, so they get the same private folder.
    // Creating it first also stops tracing-appender from complaining that it
    // can't list old logs on the very first run.
    let log_dir = data_dir.join(LOG_DIR);
    create_private_dir(&log_dir)?;
    RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("mrvmail")
        .filename_suffix("log")
        .max_log_files(KEEP_DAYS)
        .build(log_dir)
        .map_err(|error| CoreError::Logging(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_a_log_file_under_logs() {
        let dir = tempfile::tempdir().unwrap();
        let guard = init_logging(dir.path()).unwrap();
        tracing::info!("hello from the test");
        drop(guard);

        let logs: Vec<_> = std::fs::read_dir(dir.path().join(LOG_DIR))
            .unwrap()
            .collect();
        assert_eq!(logs.len(), 1);
        let text = std::fs::read_to_string(logs[0].as_ref().unwrap().path()).unwrap();
        assert!(text.contains("hello from the test"));
    }
}
