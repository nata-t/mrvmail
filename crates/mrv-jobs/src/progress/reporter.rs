use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use mrv_store::{StoreError, WriterHandle};
use mrv_types::JobId;
use rusqlite::params;
use tokio::time::Instant;

use super::{JobEvents, JobRef};

/// The job row's progress columns change at most this often.
pub const DB_EVERY: Duration = Duration::from_millis(500);
/// Progress events go out at most this often.
pub const EVENT_EVERY: Duration = Duration::from_millis(100);

#[derive(Default)]
struct Last {
    saved: Option<Instant>,
    announced: Option<Instant>,
}

// ANCHOR: progress_reporter
/// One running job's progress. An import calls it after every chunk; the
/// reporter decides when that's worth a database write (twice a second) or an
/// event (ten times a second), so a fast job doesn't flood either. The final
/// value (`done == total`) always gets both.
pub struct ProgressReporter {
    job: JobId,
    kind: String,
    writer: WriterHandle,
    events: Arc<dyn JobEvents>,
    last: Mutex<Last>,
}

impl ProgressReporter {
    #[must_use]
    pub fn new(job: JobId, kind: String, writer: WriterHandle, events: Arc<dyn JobEvents>) -> Self {
        Self {
            job,
            kind,
            writer,
            events,
            last: Mutex::new(Last::default()),
        }
    }

    /// Reports `done` out of `total` units (bytes, messages, whatever the job counts).
    ///
    /// # Errors
    ///
    /// [`StoreError`] if the progress can't be saved.
    pub async fn report(&self, done: u64, total: u64) -> Result<(), StoreError> {
        let (save, announce) = self.due(done >= total);
        if announce {
            let job = JobRef {
                id: self.job,
                kind: &self.kind,
            };
            self.events.job_progress(job, done, total);
        }
        if save {
            let (id, done, total) = (self.job.0, clamp(done), clamp(total));
            self.writer
                .write(move |tx| {
                    tx.execute(
                        "UPDATE jobs SET progress_done = ?2, progress_total = ?3 WHERE id = ?1",
                        params![id, done, total],
                    )?;
                    Ok(())
                })
                .await?;
        }
        Ok(())
    }
    // ANCHOR_END: progress_reporter

    /// Whether to save and whether to announce now, updating the clocks.
    fn due(&self, last_one: bool) -> (bool, bool) {
        let now = Instant::now();
        let mut last = self.last.lock().unwrap_or_else(PoisonError::into_inner);
        let save = last_one || last.saved.is_none_or(|t| now - t >= DB_EVERY);
        let announce = last_one || last.announced.is_none_or(|t| now - t >= EVENT_EVERY);
        if save {
            last.saved = Some(now);
        }
        if announce {
            last.announced = Some(now);
        }
        (save, announce)
    }
}

fn clamp(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}
