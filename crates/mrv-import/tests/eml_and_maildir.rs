//! The `.eml` and maildir readers on the fixtures in `mrv-testkit/fixtures/`.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use mrv_import::{eml_files, maildir_files, read_eml, read_maildir_message};
use mrv_types::MessageFlags;

fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../mrv-testkit/fixtures")
}

fn names(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn an_eml_directory_gives_its_eml_files_by_name() {
    let files = eml_files(&fixtures().join("eml")).unwrap();
    assert_eq!(names(&files), ["01-first.eml", "02-second.EML"]);
    let first = read_eml(&files[0]).unwrap();
    assert!(first.raw.starts_with(b"From: ann@example.invalid\r\n"));
}

#[test]
fn a_single_eml_file_is_itself() {
    let file = fixtures().join("eml/02-second.EML");
    assert_eq!(eml_files(&file).unwrap(), [file]);
}

#[test]
fn a_maildir_lists_cur_then_new_and_skips_dotfiles_and_tmp() {
    let files = maildir_files(&fixtures().join("maildir")).unwrap();
    assert_eq!(
        names(&files),
        [
            "1700000000.M1P1.fixture:2,S",
            "1700000001.M2P1.fixture:2,FRS",
            "1700000002.M3P1.fixture:2,P",
            "1700000003.M4P1.fixture",
        ]
    );
}

#[test]
fn maildir_messages_carry_their_flags() {
    let flags: Vec<MessageFlags> = maildir_files(&fixtures().join("maildir"))
        .unwrap()
        .iter()
        .map(|p| read_maildir_message(p).unwrap().flags)
        .collect();
    assert_eq!(
        flags,
        [
            MessageFlags::READ,
            MessageFlags::MARKED | MessageFlags::REPLIED | MessageFlags::READ,
            MessageFlags::FORWARDED,
            MessageFlags::empty(),
        ]
    );
}

#[test]
fn a_missing_path_is_an_error_but_a_missing_new_folder_is_not() {
    assert!(eml_files(&fixtures().join("nope")).is_err());
    let empty = tempfile::tempdir().unwrap();
    std::fs::create_dir(empty.path().join("cur")).unwrap();
    assert_eq!(maildir_files(empty.path()).unwrap(), Vec::<PathBuf>::new());
}
