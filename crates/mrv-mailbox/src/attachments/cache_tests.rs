use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, SystemTime};

use mrv_types::MessageId;

use super::*;

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn writes_private_files_in_private_folders() {
    let data = tempfile::tempdir().unwrap();
    let cache = AttachmentCache::new(data.path());
    let path = cache.write(MessageId(7), "report.pdf", b"%PDF").unwrap();
    assert_eq!(path, data.path().join("attachments-cache/7/report.pdf"));
    assert_eq!(fs::read(&path).unwrap(), b"%PDF");
    assert_eq!(mode(&path), 0o600);
    assert_eq!(mode(path.parent().unwrap()), 0o700);
    assert_eq!(mode(&data.path().join(CACHE_DIR)), 0o700);
    // Writing again replaces the copy and leaves nothing partial behind.
    cache.write(MessageId(7), "report.pdf", b"v2").unwrap();
    assert_eq!(fs::read(&path).unwrap(), b"v2");
    assert_eq!(fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn prunes_week_old_files_and_empty_folders() {
    let data = tempfile::tempdir().unwrap();
    let cache = AttachmentCache::new(data.path());
    assert_eq!(cache.prune(SystemTime::now()).unwrap(), 0, "no cache yet");
    let old = cache.write(MessageId(1), "old.txt", b"o").unwrap();
    let fresh = cache.write(MessageId(2), "fresh.txt", b"f").unwrap();
    // Eight days from now, both are old; one day from now, neither is.
    let day = Duration::from_hours(24);
    assert_eq!(cache.prune(SystemTime::now() + day).unwrap(), 0);
    fs::File::options()
        .write(true)
        .open(&fresh)
        .unwrap()
        .set_modified(SystemTime::now() + 2 * day)
        .unwrap();
    assert_eq!(cache.prune(SystemTime::now() + 8 * day).unwrap(), 1);
    assert!(!old.exists() && !old.parent().unwrap().exists());
    assert!(fresh.exists());
}
