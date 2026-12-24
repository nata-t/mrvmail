//! Every line a fake IMAP server read and wrote, as `C:` and `S:` lines
//! (the transaction log of `Maild.sys.mjs`). Passwords and SASL lines are
//! masked.
use std::sync::{Arc, Mutex, PoisonError};

/// The shared log of one fake server.
#[derive(Clone, Debug, Default)]
pub struct Transcript(Arc<Mutex<Vec<String>>>);

impl Transcript {
    pub(crate) fn client(&self, line: &str) {
        self.push(format!("C: {line}"));
    }

    pub(crate) fn server(&self, bytes: &[u8]) {
        self.push(format!("S: {}", String::from_utf8_lossy(bytes).trim_end()));
    }

    fn push(&self, line: String) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(line);
    }

    /// The lines so far.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// A guard that prints the transcript if the test panics while it lives.
    #[must_use]
    pub fn guard(&self) -> TranscriptGuard {
        TranscriptGuard(self.clone())
    }
}

/// Prints the transcript to stderr when dropped during a panic.
pub struct TranscriptGuard(Transcript);

impl Drop for TranscriptGuard {
    fn drop(&mut self) {
        if std::thread::panicking() {
            eprintln!("fake IMAP transcript:\n{}", self.0.lines().join("\n"));
        }
    }
}
