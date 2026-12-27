use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock before epoch")
            .as_nanos();
        let counter = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!(
            "cabi-cli-test-{name}-{}-{counter}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(path.join("docs")).expect("create temp docs dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write_docs(&self, backlog: &str, archive: &str) {
        fs::write(self.path.join("docs/cabi_backlog.jsonl"), backlog).expect("write backlog");
        fs::write(self.path.join("docs/cabi_archive.jsonl"), archive).expect("write archive");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn cabi(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cabi"))
        .args(args)
        .output()
        .expect("failed to run cabi")
}

fn cabi_in(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cabi"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("failed to run cabi")
}

fn combined(output: &Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

fn assert_stub(output: &Output) {
    assert_eq!(output.status.code(), Some(1), "expected exit 1");
    let text = combined(output);
    assert!(
        text.contains("not implemented"),
        "expected not implemented message, got: {text}"
    );
}

#[test]
fn help_lists_all_subcommands() {
    let output = cabi(&["--help"]);
    assert!(output.status.success());
    let text = combined(&output);
    for subcommand in ["validate", "next", "read", "list", "transition", "schema"] {
        assert!(
            text.contains(subcommand),
            "missing {subcommand} in help: {text}"
        );
    }
    assert!(text.contains("JSON"), "help should mention JSON default");
    assert!(text.contains("--human"), "help should mention --human");
}

#[test]
fn human_flag_is_global() {
    assert_stub(&cabi(&["--human", "next"]));
    assert_stub(&cabi(&["next", "--human"]));
}

#[test]
fn commands_reach_stubs() {
    assert_stub(&cabi(&["read", "I0"]));
    assert_stub(&cabi(&["transition", "I0", "doing"]));
    assert_stub(&cabi(&["schema"]));
    assert_stub(&cabi(&["list"]));
    assert_stub(&cabi(&["next"]));
}

#[test]
fn invalid_invocations_are_usage_errors() {
    let unknown = cabi(&["unknown"]);
    assert_eq!(unknown.status.code(), Some(2));

    let missing_arg = cabi(&["read"]);
    assert_eq!(missing_arg.status.code(), Some(2));

    let missing_status = cabi(&["transition", "I0"]);
    assert_eq!(missing_status.status.code(), Some(2));
}

#[test]
fn validate_valid_files_prints_json() {
    let dir = TempDir::new("validate-valid");
    dir.write_docs(
        concat!(
            r#"{"id":"I2","priority":0,"title":"Next item","status":"todo","tags":["cli"]}"#,
            "\n",
        ),
        concat!(
            r#"{"id":"I0","priority":0,"title":"Done item","status":"done","tags":[]}"#,
            "\n",
        ),
    );

    let output = cabi_in(dir.path(), &["validate"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"valid\":true}\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn validate_missing_file_fails_with_json_errors() {
    let dir = TempDir::new("validate-missing");
    fs::write(
        dir.path().join("docs/cabi_backlog.jsonl"),
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
    )
    .expect("write backlog");

    let output = cabi_in(dir.path(), &["validate"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("missing file"))),
        "expected missing file error, got: {errors:?}"
    );
}

#[test]
fn validate_syntax_and_schema_errors_are_collected() {
    let dir = TempDir::new("validate-invalid");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":1,"title":"Broken"#,
            "\n",
        ),
        concat!(
            r#"{"id":"I2","priority":0,"title":"Done","status":"done","tags":[],"owner":"x"}"#,
            "\n",
        ),
    );

    let output = cabi_in(dir.path(), &["validate"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stderr.is_empty());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("stdout is JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.len() >= 2,
        "expected multiple errors, got: {errors:?}"
    );
    assert!(errors.iter().all(|error| error.is_string()));
    assert!(errors.iter().any(|error| {
        error
            .as_str()
            .is_some_and(|text| text.contains("cabi_backlog.jsonl:2"))
    }));
    assert!(errors.iter().any(|error| {
        error
            .as_str()
            .is_some_and(|text| text.contains("cabi_archive.jsonl:1"))
    }));
}

#[test]
fn validate_human_output_valid_and_invalid() {
    let dir = TempDir::new("validate-human");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );

    let valid = cabi_in(dir.path(), &["validate", "--human"]);
    assert!(valid.status.success());
    assert_eq!(String::from_utf8_lossy(&valid.stdout), "valid\n");
    assert!(valid.stderr.is_empty());

    dir.write_docs(
        r#"{"id":"I01","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );
    let invalid = cabi_in(dir.path(), &["--human", "validate"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&invalid.stdout);
    assert!(!stdout.trim().is_empty());
    assert!(!stdout.contains("{\"valid\""));
    assert!(stdout.contains("cabi_backlog.jsonl:1"));
}
