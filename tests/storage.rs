mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use cabi::model::{Item, Status};
use cabi::storage::{
    ARCHIVE_PATH, BACKLOG_PATH, StorageError, read_archive, read_backlog, read_items,
    write_archive, write_backlog, write_items_atomic,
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

fn item(id: &str, priority: i64, status: Status) -> Item {
    Item {
        id: id.to_string(),
        priority: Some(priority),
        title: format!("Item {id}"),
        status,
        tags: vec!["test".to_string()],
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
fn atomic_write_roundtrip_is_canonical_and_cleans_up() {
    let dir = TempDir::new("atomic-roundtrip");
    let path = dir.path().join("nested").join("items.jsonl");
    let items = vec![
        item("I2", 4, Status::Blocked),
        Item {
            id: "I0".to_string(),
            priority: Some(0),
            title: "No tags".to_string(),
            status: Status::Todo,
            tags: Vec::new(),
        },
    ];

    write_items_atomic(&path, &items).expect("write items");
    let content = fs::read_to_string(&path).expect("read raw file");
    assert!(content.ends_with('\n'));
    assert!(!content.ends_with("\n\n"));
    assert!(content.contains(r#""tags":[]"#));
    assert_eq!(read_items(&path).expect("read items"), items);

    let parent = path.parent().expect("parent");
    let entries: Vec<_> = fs::read_dir(parent)
        .expect("read dir")
        .map(|entry| entry.expect("dir entry").file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("items.jsonl")]);
}

#[test]
fn atomic_write_overwrites_existing_file() {
    let dir = TempDir::new("overwrite");
    let path = dir.path().join("items.jsonl");
    write_items_atomic(&path, &[item("I0", 0, Status::Todo)]).expect("initial write");
    let replacement = vec![item("I1", 1, Status::Doing), item("I2", 2, Status::Done)];
    write_items_atomic(&path, &replacement).expect("overwrite");

    assert_eq!(
        read_items(&path).expect("read rewritten items"),
        replacement
    );
    let entries: Vec<_> = fs::read_dir(dir.path())
        .expect("read dir")
        .map(|entry| entry.expect("dir entry").file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("items.jsonl")]);
}

#[test]
fn empty_vec_writes_empty_file() {
    let dir = TempDir::new("empty-write");
    let path = dir.path().join("items.jsonl");
    write_items_atomic(&path, &[]).expect("write empty vec");
    assert_eq!(fs::read_to_string(&path).expect("read file"), "");
    assert!(read_items(&path).expect("read items").is_empty());
}

#[test]
fn write_backlog_sorts_while_write_archive_preserves_order() {
    let dir = TempDir::new("backlog-archive");
    fs::create_dir_all(dir.path().join("docs")).expect("create docs dir");
    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());

    let unsorted = vec![
        item("I3", 5, Status::Todo),
        item("I1", 0, Status::Doing),
        item("I2", 2, Status::Todo),
    ];
    write_backlog(&unsorted).expect("write backlog");
    let backlog = read_backlog().expect("read backlog");
    let priorities: Vec<Option<i64>> = backlog.iter().map(|item| item.priority).collect();
    assert_eq!(priorities, vec![Some(0), Some(2), Some(5)]);
    assert_eq!(
        fs::read_dir(dir.path().join("docs"))
            .expect("read docs dir")
            .count(),
        1
    );

    write_archive(&unsorted).expect("write archive");
    let archive = read_archive().expect("read archive");
    assert_eq!(archive, unsorted);

    assert_eq!(BACKLOG_PATH, "docs/cabi_backlog.jsonl");
    assert_eq!(ARCHIVE_PATH, "docs/cabi_archive.jsonl");
}

#[test]
fn write_backlog_places_proposed_items_after_prioritized_stably() {
    let dir = TempDir::new("backlog-proposed-order");
    fs::create_dir_all(dir.path().join("docs")).expect("create docs dir");
    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());

    let mut first = item("I4", 0, Status::Proposed);
    first.priority = None;
    let mut second = item("I2", 0, Status::Proposed);
    second.priority = None;
    let items = vec![
        second.clone(),
        item("I5", 5, Status::Todo),
        first.clone(),
        item("I1", 0, Status::Doing),
        item("I3", 2, Status::Todo),
    ];
    write_backlog(&items).expect("write backlog");
    let backlog = read_backlog().expect("read backlog");
    let ids: Vec<&str> = backlog.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(ids, vec!["I1", "I3", "I5", "I2", "I4"]);
    assert_eq!(backlog[3].priority, None);
    assert_eq!(backlog[4].priority, None);
}

#[test]
fn atomic_write_roundtrips_null_priority() {
    let dir = TempDir::new("atomic-null-priority");
    let path = dir.path().join("items.jsonl");
    let mut proposed = item("I1", 0, Status::Proposed);
    proposed.priority = None;
    let items = vec![item("I0", 0, Status::Todo), proposed];

    write_items_atomic(&path, &items).expect("write items");
    let content = fs::read_to_string(&path).expect("read raw file");
    assert!(content.contains(r#""priority":null"#));
    assert_eq!(read_items(&path).expect("read items"), items);
}
