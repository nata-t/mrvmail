//! The startup login check (7.4.3a).
#![allow(clippy::unwrap_used)]

use mrv_core::Core;
use mrv_testkit::TempDataDir;

// Local Folders has no servers, so a fresh profile checks nothing and
// passes; accounts are covered by `mrv-accounts`' `check_login` tests.
#[tokio::test]
async fn a_fresh_profile_has_nothing_to_check() {
    let dir = TempDataDir::new();
    let core = Core::open(dir.config()).unwrap();
    core.check_logins().await.unwrap();
}
