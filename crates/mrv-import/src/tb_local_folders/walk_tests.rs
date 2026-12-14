use std::fs;

use super::*;

/// The tree from the plan's check: `Inbox`, `Inbox.sbd/Work` and `Trash.msf`.
fn plan_tree() -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("Inbox"), b"From \r\n").unwrap();
    fs::write(root.join("Inbox.msf"), b"// summary").unwrap();
    fs::create_dir(root.join("Inbox.sbd")).unwrap();
    fs::write(root.join("Inbox.sbd/Work"), b"From \r\n").unwrap();
    fs::write(root.join("Trash.msf"), b"// summary").unwrap();
    dir
}

#[test]
fn the_plan_tree_gives_two_folders_with_the_right_flags() {
    let dir = plan_tree();
    let folders = walk_local_folders(dir.path()).unwrap();
    let names: Vec<_> = folders.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["Inbox", "Work"]);
    assert_eq!(folders[0].flags, FolderFlags::MAIL | FolderFlags::INBOX);
    assert_eq!(folders[0].sort_order, Some(0));
    assert_eq!(folders[0].parent, None);
    assert_eq!(folders[1].flags, FolderFlags::MAIL);
    assert_eq!(folders[1].parent, Some(0));
    assert_eq!(folders[1].path, dir.path().join("Inbox.sbd/Work"));
}

#[test]
fn only_top_level_names_are_default_folders() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("INBOX"), b"").unwrap();
    fs::create_dir(dir.path().join("INBOX.sbd")).unwrap();
    fs::write(dir.path().join("INBOX.sbd/Sent"), b"").unwrap();
    let folders = walk_local_folders(dir.path()).unwrap();
    assert!(folders[0].flags.contains(FolderFlags::INBOX));
    assert_eq!(folders[1].flags, FolderFlags::MAIL);
}

#[test]
fn ignored_files_and_lone_sbd_folders_are_skipped() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["msgFilterRules.dat", "popstate.dat", "Junk~", ".parentlock"] {
        fs::write(dir.path().join(name), b"").unwrap();
    }
    fs::create_dir(dir.path().join("Orphan.sbd")).unwrap();
    fs::write(dir.path().join("Orphan.sbd/Child"), b"").unwrap();
    assert_eq!(walk_local_folders(dir.path()).unwrap(), Vec::new());
}

#[test]
fn deep_nesting_keeps_parent_links() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    fs::write(root.join("A"), b"").unwrap();
    fs::create_dir_all(root.join("A.sbd/B.sbd")).unwrap();
    fs::write(root.join("A.sbd/B"), b"").unwrap();
    fs::write(root.join("A.sbd/B.sbd/C"), b"").unwrap();
    fs::write(root.join("Z"), b"").unwrap();
    let folders = walk_local_folders(root).unwrap();
    let shape: Vec<_> = folders
        .iter()
        .map(|f| (f.name.as_str(), f.parent))
        .collect();
    assert_eq!(
        shape,
        [("A", None), ("B", Some(0)), ("C", Some(1)), ("Z", None)]
    );
}

#[test]
fn escaped_file_names_are_decoded() {
    assert_eq!(decode_file_name("Work%2FOld"), "Work/Old");
    assert_eq!(decode_file_name("100%"), "100%");
    assert_eq!(decode_file_name("%zz%2"), "%zz%2");
    assert_eq!(decode_file_name("%E2%82%AC"), "€");
}
