mod common;

use std::fs;
use std::path::PathBuf;

use cabi::validate::validate_files;

use common::TempDir;

struct Fixture {
    dir: TempDir,
    backlog: PathBuf,
    archive: PathBuf,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let dir = TempDir::new(name);
        let backlog = dir.path().join("backlog.jsonl");
        let archive = dir.path().join("archive.jsonl");
        Self {
            dir,
            backlog,
            archive,
        }
    }

    fn write(&self, backlog: &str, archive: &str) {
        fs::write(&self.backlog, backlog).expect("write backlog");
        fs::write(&self.archive, archive).expect("write archive");
    }

    fn validate(&self) -> Vec<cabi::validate::ValidationError> {
        validate_files(&self.backlog, &self.archive)
    }

    fn messages(&self) -> Vec<String> {
        self.validate().iter().map(ToString::to_string).collect()
    }
}

fn item(id: &str, priority: i64, title: &str, status: &str) -> String {
    format!(
        r#"{{"id":"{id}","priority":{priority},"title":"{title}","status":"{status}","tags":[]}}"#
    )
}

fn assert_has(messages: &[String], needle: &str) {
    assert!(
        messages.iter().any(|message| message.contains(needle)),
        "expected message containing {needle:?}, got: {messages:#?}"
    );
}

#[test]
fn valid_files_with_gaps_and_empty_archive_pass() {
    let fixture = Fixture::new("valid");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 0, "First", "todo"),
            item("I5", 3, "Second", "blocked")
        ),
        "",
    );
    assert!(fixture.validate().is_empty());

    fixture.write(
        &format!("{}\n", item("I0", 0, "First", "doing")),
        &format!(
            "{}\n{}\n",
            item("I2", 7, "Old", "done"),
            item("I9", 1, "Older", "done")
        ),
    );
    assert!(fixture.validate().is_empty());
}

#[test]
fn missing_files_are_reported_independently() {
    let fixture = Fixture::new("missing");
    let errors = validate_files(
        fixture.dir.path().join("no-backlog.jsonl"),
        fixture.dir.path().join("no-archive.jsonl"),
    );
    assert_eq!(errors.len(), 2);
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "no-backlog.jsonl");
    assert_has(&messages, "no-archive.jsonl");
    assert_has(&messages, "missing file");
}

#[test]
fn blank_line_is_rejected_with_line_number() {
    let fixture = Fixture::new("blank");
    fixture.write(
        &format!(
            "{}\n\n{}\n",
            item("I0", 0, "First", "todo"),
            item("I1", 1, "Second", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "blank line");
}

#[test]
fn invalid_json_and_unknown_fields_and_invalid_status_are_reported() {
    let fixture = Fixture::new("parse-errors");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n",
            r#"{"id":"I0","priority":0,"title":"Broken""#,
            r#"{"id":"I1","priority":1,"title":"Extra","status":"todo","tags":[],"owner":"x"}"#,
            r#"{"id":"I2","priority":2,"title":"Status","status":"later","tags":[]}"#
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 3, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:1");
    assert_has(&messages, "invalid JSON");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "unknown field");
    assert_has(&messages, "backlog.jsonl:3");
    assert_has(&messages, "unknown variant `later`");
}

#[test]
fn id_format_and_duplicate_ids_across_files_are_reported() {
    let fixture = Fixture::new("ids");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n{}\n",
            item("I0", 0, "Valid", "todo"),
            item("I01", 1, "Leading zero", "todo"),
            item("I", 2, "No digits", "todo"),
            item("X3", 3, "Bad prefix", "todo")
        ),
        &format!("{}\n", item("I0", 0, "Duplicate across files", "done")),
    );
    let messages = fixture.messages();
    assert_has(&messages, "invalid id \"I01\"");
    assert_has(&messages, "invalid id \"I\"");
    assert_has(&messages, "invalid id \"X3\"");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "duplicate id \"I0\"");
}

#[test]
fn negative_priorities_duplicate_priorities_and_missing_zero_are_reported() {
    let fixture = Fixture::new("priorities");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 2, "Two", "todo"),
            item("I1", 2, "Again", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_has(&messages, "duplicate priority 2");
    assert_has(&messages, "priority 0");

    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", -1, "Negative", "todo"),
            item("I1", 0, "Zero", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_has(&messages, "priority must be non-negative");
    assert!(
        !messages
            .iter()
            .any(|message| message.contains("priority 0")),
        "priority 0 exists, got: {messages:#?}"
    );
}

#[test]
fn blocked_item_at_priority_zero_is_rejected() {
    let fixture = Fixture::new("blocked-zero");
    fixture.write(&format!("{}\n", item("I0", 0, "Blocked", "blocked")), "");
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "blocked");
    assert_has(&messages, "priority 0");
}

#[test]
fn done_in_backlog_and_non_done_in_archive_are_rejected() {
    let fixture = Fixture::new("placement");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 0, "Open", "todo"),
            item("I1", 1, "Finished", "done")
        ),
        &format!(
            "{}\n{}\n",
            item("I2", 0, "Archived open", "doing"),
            item("I3", 1, "Archived done", "done")
        ),
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 2, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "done items are not allowed in the backlog");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "only done items are allowed in the archive");
}

#[test]
fn title_length_uses_character_count_and_limit_is_60() {
    let fixture = Fixture::new("titles");
    let title_60 = "é".repeat(60);
    let title_61 = "a".repeat(61);
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 0, &title_60, "todo"),
            item("I1", 1, &title_61, "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "title exceeds 60 characters (got 61)");
}

#[test]
fn unsorted_backlog_is_rejected() {
    let fixture = Fixture::new("sorting");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n",
            item("I0", 0, "Zero", "todo"),
            item("I1", 5, "Five", "todo"),
            item("I2", 3, "Three", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:3");
    assert_has(&messages, "not sorted");
}

#[test]
fn multiple_errors_are_collected_across_both_files() {
    let fixture = Fixture::new("multiple");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I01", 0, "Bad id", "todo"),
            item("I2", 1, "Done here", "done")
        ),
        &format!(
            "{}\n{}\n",
            item("I01", 0, "Duplicate and wrong status", "todo"),
            r#"{"id":"I4","priority":1,"title":"Extra field","status":"done","tags":[],"x":1}"#
        ),
    );
    let messages = fixture.messages();
    assert!(
        messages.len() >= 5,
        "expected many errors, got: {messages:#?}"
    );
    assert_has(&messages, "backlog.jsonl:1");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "archive.jsonl:2");
    assert_has(&messages, "duplicate id \"I01\"");
}

#[test]
fn negative_priority_in_archive_is_rejected() {
    let fixture = Fixture::new("archive-negative-priority");
    fixture.write(
        &format!("{}\n", item("I0", 0, "Open", "todo")),
        &format!("{}\n", item("I1", -1, "Archived negative", "done")),
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "priority must be non-negative");
}

#[test]
fn duplicate_ids_within_archive_are_rejected() {
    let fixture = Fixture::new("archive-duplicate-ids");
    fixture.write(
        &format!("{}\n", item("I0", 0, "Open", "todo")),
        &format!(
            "{}\n{}\n",
            item("I1", 1, "First archived", "done"),
            item("I1", 2, "Second archived", "done")
        ),
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "archive.jsonl:2");
    assert_has(&messages, "duplicate id \"I1\"");
}
