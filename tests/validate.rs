mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use cabi::validate::{validate_default, validate_files, validate_files_with_prefix};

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
fn valid_files_with_contiguous_priorities_and_archive_gaps_pass() {
    let fixture = Fixture::new("valid");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 0, "First", "todo"),
            item("I5", 1, "Second", "blocked")
        ),
        "",
    );
    assert!(fixture.validate().is_empty());

    fixture.write(
        &format!("{}\n", item("I0", 0, "First", "doing")),
        &format!(
            "{}\n{}\n{}\n",
            item("I2", 7, "Old", "done"),
            item("I9", 1, "Older", "done"),
            item("I10", 7, "Duplicate archived priority", "done")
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
fn non_regular_backlog_and_archive_paths_are_reported_independently() {
    let fixture = Fixture::new("non-regular");
    fs::create_dir(&fixture.backlog).expect("create backlog dir");
    fs::create_dir(&fixture.archive).expect("create archive dir");

    let errors = fixture.validate();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 2, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl");
    assert_has(&messages, "archive.jsonl");
    assert_has(&messages, "not a regular file");
    assert!(
        !messages.iter().any(|message| message.contains("I/O error")),
        "non-regular paths must not be generic I/O errors: {messages:#?}"
    );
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
fn priority_gap_in_prioritized_backlog_is_rejected() {
    let fixture = Fixture::new("priority-gap");
    fixture.write(
        &format!(
            "{}\n{}\n",
            item("I0", 0, "Zero", "todo"),
            item("I1", 2, "Gap", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl");
    assert_has(&messages, "contiguous from 0");
    assert_has(&messages, "missing 1");
}

#[test]
fn multiple_priority_gaps_are_reported_together() {
    let fixture = Fixture::new("priority-gaps");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n",
            item("I0", 0, "Zero", "todo"),
            item("I1", 2, "Two", "todo"),
            item("I2", 4, "Four", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "contiguous from 0 through 2");
    assert_has(&messages, "missing 1");
    assert_has(&messages, "unexpected 4");
}

#[test]
fn blank_titles_are_rejected_while_whitespace_within_title_is_allowed() {
    let fixture = Fixture::new("blank-titles");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n{}\n",
            item("I0", 0, "", "todo"),
            item("I1", 1, "   ", "todo"),
            item("I2", 2, "\\t\\n", "todo"),
            item("I3", 3, "Has space", "todo")
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 3, "got: {messages:#?}");
    for line in 1..=3 {
        assert_has(&messages, &format!("backlog.jsonl:{line}"));
    }
    assert_has(&messages, "blank");
    assert_has(&messages, "whitespace-only");
}

#[test]
fn unsorted_backlog_is_rejected() {
    let fixture = Fixture::new("sorting");
    fixture.write(
        &format!(
            "{}\n{}\n{}\n",
            item("I0", 0, "Zero", "todo"),
            item("I1", 2, "Two", "todo"),
            item("I2", 1, "One", "todo")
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

#[test]
fn default_prefix_accepts_i_ids() {
    let fixture = Fixture::new("default-prefix");
    fixture.write(&format!("{}\n", item("I0", 0, "Default", "todo")), "");
    assert!(fixture.validate().is_empty());
}

#[test]
fn custom_prefix_accepts_matching_ids_and_rejects_default_ids() {
    let fixture = Fixture::new("custom-prefix");
    fixture.write(&format!("{}\n", item("T0", 0, "Custom", "todo")), "");
    assert!(validate_files_with_prefix(&fixture.backlog, &fixture.archive, "T").is_empty());

    fixture.write(&format!("{}\n", item("I0", 0, "Mismatched", "todo")), "");
    let errors = validate_files_with_prefix(&fixture.backlog, &fixture.archive, "T");
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "invalid id \"I0\"");
    assert_has(&messages, "expected T<digits>");
}

#[test]
fn malformed_config_is_reported_as_validation_error_on_config_path() {
    let dir = TempDir::with_docs("validate-config-malformed");
    dir.write_docs(&format!("{}\n", item("I0", 0, "Item", "todo")), "");
    dir.write_config("{");

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/cabi_config.json");
    assert_has(&messages, "invalid config JSON");
    // Per-id checks are skipped on config errors; other checks still run.
    dir.write_docs(
        &format!("{}\n", item("I01", 0, &"a".repeat(61), "todo")),
        "",
    );
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(
        !messages
            .iter()
            .any(|message| message.contains("invalid id")),
        "id checks should be skipped on config error: {messages:#?}"
    );
    assert_has(&messages, "title exceeds 60 characters");
}

#[test]
fn invalid_prefix_config_is_reported_as_validation_error() {
    let dir = TempDir::with_docs("validate-config-invalid-prefix");
    dir.write_docs(&format!("{}\n", item("I0", 0, "Item", "todo")), "");
    dir.write_config(r#"{"issue_prefix":"bad prefix"}"#);

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/cabi_config.json");
    assert_has(&messages, "invalid issue_prefix");
}

#[test]
fn config_read_error_is_reported_as_validation_error() {
    let dir = TempDir::with_docs("validate-config-read-error");
    dir.write_docs(&format!("{}\n", item("I0", 0, "Item", "todo")), "");
    // A directory at the config path triggers a read error rather than NotFound.
    fs::create_dir(dir.path().join("docs/cabi_config.json")).expect("create config dir");

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/cabi_config.json");
    assert_has(&messages, "I/O error");
}

#[test]
fn proposed_only_backlog_is_valid_without_priority_zero() {
    let fixture = Fixture::new("proposed-only");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":null,"title":"First idea","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":null,"title":"Second idea","status":"proposed","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert!(messages.is_empty(), "got: {messages:#?}");
}

#[test]
fn mixed_backlog_allows_proposed_after_sorted_prioritized() {
    let fixture = Fixture::new("mixed-proposed");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I2","priority":1,"title":"Later","status":"blocked","tags":[]}"#,
            "\n",
            r#"{"id":"I3","priority":null,"title":"Idea A","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":null,"title":"Idea B","status":"proposed","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert!(messages.is_empty(), "got: {messages:#?}");
}

#[test]
fn proposed_with_integer_priority_is_rejected() {
    let fixture = Fixture::new("proposed-priority");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":2,"title":"Idea","status":"proposed","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:2");
    assert_has(&messages, "proposed");
    assert_has(&messages, "null");
}

#[test]
fn non_proposed_with_null_priority_is_rejected_in_both_files() {
    let fixture = Fixture::new("null-priority");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":null,"title":"No priority","status":"todo","tags":[]}"#,
            "\n",
        ),
        concat!(
            r#"{"id":"I1","priority":null,"title":"Archived no priority","status":"done","tags":[]}"#,
            "\n",
        ),
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 2, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:1");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "integer priority");
    assert_has(&messages, "null");
}

#[test]
fn proposed_in_archive_is_rejected() {
    let fixture = Fixture::new("proposed-archive");
    fixture.write(
        &format!("{}\n", item("I0", 0, "Next", "todo")),
        concat!(
            r#"{"id":"I1","priority":null,"title":"Archived idea","status":"proposed","tags":[]}"#,
            "\n",
        ),
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "archive.jsonl:1");
    assert_has(&messages, "only done items are allowed in the archive");
}

#[test]
fn prioritized_item_after_proposed_is_rejected() {
    let fixture = Fixture::new("prioritized-after-proposed");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":null,"title":"Idea","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I2","priority":1,"title":"Too late","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "backlog.jsonl:3");
    assert_has(&messages, "not sorted");
    assert_has(&messages, "proposed");
}

#[test]
fn prioritized_priority_rules_ignore_proposed_items() {
    let fixture = Fixture::new("priorities-ignore-proposed");
    fixture.write(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":null,"title":"Idea A","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I2","priority":null,"title":"Idea B","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I3","priority":-1,"title":"Negative","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert_has(&messages, "priority must be non-negative");
    assert!(
        !messages.iter().any(|m| m.contains("duplicate priority")),
        "null priorities must not be treated as duplicates: {messages:#?}"
    );
    assert!(
        !messages
            .iter()
            .any(|m| m.contains("missing") || m.contains("must contain an item with priority 0")),
        "priority 0 exists among prioritized items: {messages:#?}"
    );

    fixture.write(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":0,"title":"Duplicate","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let messages = fixture.messages();
    assert_has(&messages, "duplicate priority 0");
}

fn write_details(dir: &TempDir, item_id: &str, content: &str) {
    let item_dir = dir.path().join("docs/plans").join(item_id);
    fs::create_dir_all(&item_dir).expect("create item plan dir");
    fs::write(item_dir.join("details.md"), content).expect("write details");
}

#[test]
fn configured_validation_requires_details_for_present_items() {
    let dir = TempDir::with_docs("validate-details-present");
    dir.write_docs(
        &format!(
            "{}\n{}\n",
            item("I0", 0, "Open", "todo"),
            item("I1", 1, "Idea", "proposed").replace("\"priority\":1", "\"priority\":null")
        ),
        &format!("{}\n", item("I2", 0, "Archived", "done")),
    );
    write_details(&dir, "I0", "Open details.\n");
    write_details(&dir, "I1", "Idea details.\n");
    write_details(&dir, "I2", "Archived details.\n");

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert!(messages.is_empty(), "got: {messages:#?}");
}

#[test]
fn missing_directory_and_blank_details_are_reported_for_backlog_and_archive() {
    let dir = TempDir::with_docs("validate-details-errors");
    dir.write_docs(
        &format!(
            "{}\n{}\n{}\n",
            item("I0", 0, "Open", "todo"),
            item("I1", 1, "Directory details", "todo"),
            item("I2", 2, "Blank details", "todo")
        ),
        &format!("{}\n", item("I3", 0, "Archived", "done")),
    );
    fs::create_dir_all(dir.path().join("docs/plans/I1/details.md"))
        .expect("create details directory");
    write_details(&dir, "I2", " \n\t\r\n");
    // I0 and I3 have no details file at all.

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 4, "got: {messages:#?}");

    assert_has(&messages, "I0");
    assert_has(&messages, "missing details file");
    assert_has(&messages, "docs/plans/I0/details.md");
    assert_has(&messages, "I1");
    assert_has(&messages, "not a regular file");
    assert_has(&messages, "docs/plans/I1/details.md");
    assert_has(&messages, "I2");
    assert_has(&messages, "blank");
    assert_has(&messages, "docs/plans/I2/details.md");
    assert_has(&messages, "I3");
    assert_has(&messages, "missing details file");
    assert_has(&messages, "docs/plans/I3/details.md");
}

#[test]
fn configured_validation_uses_custom_plans_path_for_details() {
    let dir = TempDir::with_docs("validate-details-custom");
    dir.write_docs(
        &format!("{}\n", item("I0", 0, "Open", "todo")),
        &format!("{}\n", item("I1", 0, "Archived", "done")),
    );
    dir.write_config(r#"{"plans_path":"work/items/<itemid>/"}"#);
    let custom_dir = dir.path().join("work/items/I0");
    fs::create_dir_all(&custom_dir).expect("create custom item dir");
    fs::write(custom_dir.join("details.md"), "Custom open details.\n").expect("write details");

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_eq!(messages.len(), 1, "got: {messages:#?}");
    assert_has(&messages, "I1");
    assert_has(&messages, "work/items/I1/details.md");

    let custom_archive_dir = dir.path().join("work/items/I1");
    fs::create_dir_all(&custom_archive_dir).expect("create custom archive dir");
    fs::write(
        custom_archive_dir.join("details.md"),
        "Custom archive details.\n",
    )
    .expect("write details");
    let errors = validate_default();
    assert!(errors.is_empty(), "got: {errors:#?}");
}

#[test]
fn invalid_path_settings_are_reported_as_validation_errors_with_other_errors() {
    let dir = TempDir::with_docs("validate-invalid-path-config");
    dir.write_docs(&format!("{}\n", item("I0", 0, &"a".repeat(61), "todo")), "");
    dir.write_config(r#"{"backlog_path":"state/open.jsonl","archive_path":"state/./open.jsonl"}"#);

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/cabi_config.json");
    assert_has(&messages, "must not resolve to the same path");
    assert_has(&messages, "title exceeds 60 characters");
    assert!(
        !messages
            .iter()
            .any(|message| message.contains("details.md")),
        "details checks need a valid config: {messages:#?}"
    );
}

#[test]
fn config_path_collision_is_reported_with_other_errors() {
    let dir = TempDir::with_docs("validate-config-path-collision");
    dir.write_docs(&format!("{}\n", item("I0", 0, &"a".repeat(61), "todo")), "");
    dir.write_config(r#"{"backlog_path":"docs/./cabi_config.json"}"#);

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = validate_default();
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/cabi_config.json");
    assert_has(&messages, "config path and backlog_path");
    assert_has(&messages, "must not resolve to the same path");
    assert_has(&messages, "title exceeds 60 characters");
}

#[test]
fn custom_config_path_colliding_with_archive_is_reported() {
    let dir = TempDir::with_docs("validate-custom-config-collision");
    dir.write_docs(&format!("{}\n", item("I0", 0, "Valid", "todo")), "");
    dir.write_config(r#"{"archive_path":"docs/../docs/cabi_config.json"}"#);

    let _lock = lock_cwd();
    let _cwd = CwdGuard::change_to(dir.path());
    let errors = cabi::validate::validate_configured("docs/./cabi_config.json");
    let messages: Vec<String> = errors.iter().map(ToString::to_string).collect();
    assert_has(&messages, "docs/./cabi_config.json");
    assert_has(&messages, "config path and archive_path");
    assert_has(&messages, "must not resolve to the same path");
}
