mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use cabi::storage::{
    ARCHIVE_PATH, BACKLOG_PATH, StorageError, read_archive, read_backlog, read_items,
};

use common::TempDir;

static CWD_LOCK: Mutex<()> = Mutex::new(());

struct CwdGuard {
    original: PathBuf,
}

impl CwdGuard {
    fn change_to(path: &Path) -> Self {
        let original = std::env::current_dir().expect("current dir");
        std::env::set_current_dir(path).expect("change dir");
        Self { original }
    }
}

impl Drop for CwdGuard {
    fn drop(&mut self) {
        let _ = std::env::set_current_dir(&self.original);
    }
}

fn lock_cwd() -> MutexGuard<'static, ()> {
    CWD_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[test]
fn reading_valid_jsonl_preserves_file_order() {
    let dir = TempDir::new("read-valid");
    let path = dir.path().join("items.jsonl");
    fs::write(
        &path,
        concat!(
            r#"{"id":"I2","priority":5,"title":"Second id","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I0","priority":1,"title":"First id","status":"doing"}"#,
            "\n",
        ),
    )
    .expect("write fixture");

    let items = read_items(&path).expect("read items");
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].id, "I2");
    assert_eq!(items[1].id, "I0");
    assert_eq!(items[1].tags, Vec::<String>::new());
}

#[test]
fn reading_empty_file_yields_empty_vec() {
    let dir = TempDir::new("read-empty");
    let path = dir.path().join("empty.jsonl");
    fs::write(&path, "").expect("write empty file");
    assert!(read_items(&path).expect("read empty file").is_empty());
}

#[test]
fn blank_line_fails_with_line_number() {
    let dir = TempDir::new("blank-line");
    let path = dir.path().join("items.jsonl");
    fs::write(
        &path,
        concat!(
            r#"{"id":"I0","priority":0,"title":"Valid","status":"todo"}"#,
            "\n\n",
            r#"{"id":"I1","priority":1,"title":"Valid","status":"todo"}"#,
            "\n",
        ),
    )
    .expect("write fixture");

    let error = read_items(&path).expect_err("blank line must fail");
    match &error {
        StorageError::BlankLine { line, .. } => assert_eq!(*line, 2),
        other => panic!("expected BlankLine error, got {other:?}"),
    }
    let text = error.to_string();
    assert!(text.contains(":2:"), "error should include line 2: {text}");
    assert!(text.contains("blank line"), "unexpected message: {text}");
}

#[test]
fn invalid_json_fails_with_line_number() {
    let dir = TempDir::new("invalid-json");
    let path = dir.path().join("items.jsonl");
    fs::write(
        &path,
        concat!(
            r#"{"id":"I0","priority":0,"title":"Valid","status":"todo"}"#,
            "\n",
            r#"{"id":"I1","priority":1,"title":"Broken"#,
            "\n",
        ),
    )
    .expect("write fixture");

    let error = read_items(&path).expect_err("invalid JSON must fail");
    match &error {
        StorageError::MalformedJson { line, .. } => assert_eq!(*line, 2),
        other => panic!("expected MalformedJson error, got {other:?}"),
    }
    let text = error.to_string();
    assert!(text.contains(":2:"), "error should include line 2: {text}");
}

#[test]
fn missing_file_is_an_error() {
    let dir = TempDir::new("missing-file");
    let path = dir.path().join("does-not-exist.jsonl");

    let error = read_items(&path).expect_err("missing file must fail");
    match &error {
        StorageError::MissingFile(missing) => assert_eq!(missing, &path),
        other => panic!("expected MissingFile error, got {other:?}"),
    }
}

#[test]
fn read_backlog_and_archive_use_default_paths() {
    let dir = TempDir::new("backlog-archive");
    fs::create_dir_all(dir.path().join("docs")).expect("create docs dir");
    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());

    let backlog_line = r#"{"id":"I1","priority":0,"title":"Open","status":"doing","tags":[]}"#;
    let archive_line = r#"{"id":"I9","priority":0,"title":"Closed","status":"done","tags":[]}"#;
    fs::write(dir.path().join(BACKLOG_PATH), format!("{backlog_line}\n")).expect("write backlog");
    fs::write(dir.path().join(ARCHIVE_PATH), format!("{archive_line}\n")).expect("write archive");

    let backlog = read_backlog().expect("read backlog");
    assert_eq!(backlog.len(), 1);
    assert_eq!(backlog[0].id, "I1");
    let archive = read_archive().expect("read archive");
    assert_eq!(archive.len(), 1);
    assert_eq!(archive[0].id, "I9");
}
