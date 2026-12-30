mod common;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use common::TempDir;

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

#[test]
fn help_lists_only_read_only_subcommands() {
    let output = cabi(&["--help"]);
    assert!(output.status.success());
    let text = combined(&output);
    for subcommand in ["validate", "next", "read", "list", "schema"] {
        assert!(
            text.contains(subcommand),
            "missing {subcommand} in help: {text}"
        );
    }
    for removed in ["init", "transition"] {
        assert!(
            !text.contains(removed),
            "removed subcommand {removed} still in help: {text}"
        );
    }
    assert!(text.contains("JSON"), "help should mention JSON output");
    assert!(text.contains("--json"), "help should mention --json");
    assert!(
        !text.contains("--human"),
        "help should not mention removed --human flag"
    );
}

#[test]
fn json_flag_is_global() {
    let before = cabi(&["--json", "schema"]);
    let after = cabi(&["schema", "--json"]);
    for output in [&before, &after] {
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
    }
    assert_eq!(before.stdout, after.stdout);
    let pretty = cabi(&["schema"]);
    assert!(pretty.status.success());
    assert!(pretty.stderr.is_empty());
    assert_ne!(before.stdout, pretty.stdout);
}

#[test]
fn invalid_invocations_are_usage_errors() {
    let unknown = cabi(&["--json", "unknown"]);
    assert_eq!(unknown.status.code(), Some(2));

    let missing_arg = cabi(&["--json", "read"]);
    assert_eq!(missing_arg.status.code(), Some(2));

    for args in [
        vec!["--json", "init"],
        vec!["--json", "transition", "I0", "doing"],
    ] {
        let removed = cabi(&args);
        assert_eq!(removed.status.code(), Some(2));
    }
}

#[test]
fn read_only_commands_never_create_or_modify_files() {
    let dir = TempDir::with_docs("cli-readonly");
    let backlog = concat!(
        r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":["cli"]}"#,
        "\n",
    );
    let archive = concat!(
        r#"{"id":"I9","priority":0,"title":"Done","status":"done","tags":[]}"#,
        "\n",
    );
    dir.write_docs(backlog, archive);
    dir.write_details("I0", "Details for I0.\n");
    dir.write_details("I9", "Details for I9.\n");
    let backlog_path = dir.path().join("docs/cabi_backlog.jsonl");
    let archive_path = dir.path().join("docs/cabi_archive.jsonl");
    let backlog_before = fs::read(&backlog_path).expect("read backlog before");
    let archive_before = fs::read(&archive_path).expect("read archive before");

    let commands: &[&[&str]] = &[
        &["validate"],
        &["--json", "validate"],
        &["list"],
        &["--json", "list"],
        &["next"],
        &["--json", "next"],
        &["read", "I0"],
        &["--json", "read", "I9"],
        &["schema"],
        &["--json", "schema"],
    ];
    for args in commands {
        let output = cabi_in(dir.path(), args);
        assert!(
            output.status.success(),
            "command {args:?} failed: {}",
            combined(&output)
        );
    }
    assert_eq!(
        fs::read(&backlog_path).expect("read backlog after"),
        backlog_before
    );
    assert_eq!(
        fs::read(&archive_path).expect("read archive after"),
        archive_before
    );

    let fresh = TempDir::new("cli-readonly-fresh");
    for args in [
        &["validate"][..],
        &["--json", "list"],
        &["--json", "next"],
        &["--json", "read", "I0"],
    ] {
        let output = cabi_in(fresh.path(), args);
        assert_eq!(output.status.code(), Some(1));
        assert!(
            !fresh.path().join("docs").exists(),
            "command {args:?} created docs directory"
        );
    }
    let schema = cabi_in(fresh.path(), &["--json", "schema"]);
    assert!(schema.status.success());
    assert!(!fresh.path().join("docs").exists());
}

#[test]
fn validate_valid_files_prints_json() {
    let dir = TempDir::with_docs("validate-valid");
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
    dir.write_details("I2", "Details for I2.\n");
    dir.write_details("I0", "Details for I0.\n");

    let output = cabi_in(dir.path(), &["--json", "validate"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"valid\":true}\n"
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn validate_missing_file_fails_with_json_errors() {
    let dir = TempDir::with_docs("validate-missing");
    fs::write(
        dir.path().join("docs/cabi_backlog.jsonl"),
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
    )
    .expect("write backlog");

    let output = cabi_in(dir.path(), &["--json", "validate"]);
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
    let dir = TempDir::with_docs("validate-invalid");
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

    let output = cabi_in(dir.path(), &["--json", "validate"]);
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
    let dir = TempDir::with_docs("validate-human");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );
    dir.write_details("I0", "Details for I0.\n");

    let valid = cabi_in(dir.path(), &["validate"]);
    assert!(valid.status.success());
    assert_eq!(String::from_utf8_lossy(&valid.stdout), "valid\n");
    assert!(valid.stderr.is_empty());

    dir.write_docs(
        r#"{"id":"I01","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );
    let invalid = cabi_in(dir.path(), &["validate"]);
    assert_eq!(invalid.status.code(), Some(1));
    assert!(invalid.stderr.is_empty());
    let stdout = String::from_utf8_lossy(&invalid.stdout);
    assert!(!stdout.trim().is_empty());
    assert!(!stdout.contains("{\"valid\""));
    assert!(stdout.contains("cabi_backlog.jsonl:1"));
}

fn assert_json_error(output: &Output, needle: &str) {
    assert_eq!(output.status.code(), Some(1), "expected exit 1");
    assert!(
        output.stdout.is_empty(),
        "expected empty stdout, got: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    let value: serde_json::Value = serde_json::from_str(&stderr)
        .unwrap_or_else(|error| panic!("stderr is not JSON ({error}): {stderr}"));
    let message = value["error"]
        .as_str()
        .unwrap_or_else(|| panic!("missing error string: {stderr}"));
    assert!(
        message.contains(needle),
        "expected error containing {needle:?}, got: {message}"
    );
}

#[test]
fn list_prints_json_array_in_file_order() {
    let dir = TempDir::with_docs("list-json");
    dir.write_docs(
        concat!(
            r#"{"id":"I3","priority":0,"title":"First","status":"todo","tags":["cli"]}"#,
            "\n",
            r#"{"id":"I1","priority":2,"title":"Second","status":"doing","tags":[]}"#,
            "\n",
        ),
        "",
    );

    let output = cabi_in(dir.path(), &["--json", "list"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            r#"[{"id":"I3","priority":0,"title":"First","status":"todo","tags":["cli"]},"#,
            r#"{"id":"I1","priority":2,"title":"Second","status":"doing","tags":[]}]"#,
            "\n",
        )
    );
}

#[test]
fn list_default_prints_aligned_markdown_table_without_tags() {
    let dir = TempDir::with_docs("list-human");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"First","status":"todo","tags":["cli","core"]}"#,
            "\n",
            r#"{"id":"I1","priority":1,"title":"Second","status":"blocked","tags":[]}"#,
            "\n",
        ),
        "",
    );

    let output = cabi_in(dir.path(), &["list"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            "| id  | priority | title  | status  |\n",
            "| --- | -------- | ------ | ------- |\n",
            "| I0  | 0        | First  | todo    |\n",
            "| I1  | 1        | Second | blocked |\n",
        )
    );
    assert!(
        !String::from_utf8_lossy(&output.stdout).contains("tags"),
        "markdown table must not include tags"
    );
}

#[test]
fn list_markdown_table_escapes_pipes_and_newlines_and_aligns_long_values() {
    let dir = TempDir::with_docs("list-table-escape");
    dir.write_docs(
        concat!(
            r#"{"id":"I10","priority":null,"title":"Pipe | and\nnewline","status":"proposed","tags":["x"]}"#,
            "\n",
        ),
        "",
    );

    let output = cabi_in(dir.path(), &["list"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        concat!(
            "| id  | priority | title               | status   |\n",
            "| --- | -------- | ------------------- | -------- |\n",
            "| I10 | null     | Pipe \\| and newline | proposed |\n",
        )
    );
}

#[test]
fn list_empty_backlog_outputs_empty_array_or_nothing_in_human_mode() {
    let dir = TempDir::with_docs("list-empty");
    dir.write_docs("", "");

    let json = cabi_in(dir.path(), &["--json", "list"]);
    assert!(json.status.success());
    assert!(json.stderr.is_empty());
    assert_eq!(String::from_utf8_lossy(&json.stdout), "[]\n");

    let human = cabi_in(dir.path(), &["list"]);
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    assert!(human.stdout.is_empty());
}

#[test]
fn read_finds_items_in_backlog_and_archive() {
    let dir = TempDir::with_docs("read-found");
    dir.write_docs(
        concat!(
            r#"{"id":"I2","priority":0,"title":"Open item","status":"doing","tags":["cli"]}"#,
            "\n",
        ),
        concat!(
            r#"{"id":"I0","priority":0,"title":"Done item","status":"done","tags":[]}"#,
            "\n",
        ),
    );

    let backlog = cabi_in(dir.path(), &["--json", "read", "I2"]);
    assert!(backlog.status.success());
    assert!(backlog.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&backlog.stdout),
        "{\"id\":\"I2\",\"priority\":0,\"title\":\"Open item\",\"status\":\"doing\",\"tags\":[\"cli\"]}\n"
    );

    let archive = cabi_in(dir.path(), &["--json", "read", "I0"]);
    assert!(archive.status.success());
    assert!(archive.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&archive.stdout),
        "{\"id\":\"I0\",\"priority\":0,\"title\":\"Done item\",\"status\":\"done\",\"tags\":[]}\n"
    );

    let human = cabi_in(dir.path(), &["read", "I0"]);
    assert!(human.status.success());
    assert!(human.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&human.stdout),
        "id: I0\npriority: 0\ntitle: Done item\nstatus: done\ntags: -\n"
    );
}

#[test]
fn read_unknown_id_reports_json_or_human_error() {
    let dir = TempDir::with_docs("read-unknown");
    dir.write_docs(
        r#"{"id":"I2","priority":0,"title":"Open item","status":"todo","tags":[]}"#,
        "",
    );

    let json = cabi_in(dir.path(), &["--json", "read", "I999"]);
    assert_json_error(&json, "I999");

    let human = cabi_in(dir.path(), &["read", "I999"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(human.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert!(stderr.contains("I999"), "unexpected stderr: {stderr}");
    assert!(
        !stderr.trim_start().starts_with('{'),
        "expected plain text: {stderr}"
    );
}

#[test]
fn list_and_read_propagate_missing_file_errors() {
    let dir = TempDir::with_docs("list-read-missing");

    let list = cabi_in(dir.path(), &["--json", "list"]);
    assert_json_error(&list, "missing file");

    let read = cabi_in(dir.path(), &["--json", "read", "I0"]);
    assert_json_error(&read, "missing file");

    let human = cabi_in(dir.path(), &["list"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(human.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert!(
        stderr.contains("missing file"),
        "unexpected stderr: {stderr}"
    );
    assert!(
        !stderr.trim_start().starts_with('{'),
        "expected plain text: {stderr}"
    );
}

#[test]
fn next_returns_priority_zero_item_as_json() {
    for (status, title) in [("todo", "Todo next"), ("doing", "Doing next")] {
        let dir = TempDir::with_docs("next-json");
        dir.write_docs(
            &format!(
                "{{\"id\":\"I2\",\"priority\":1,\"title\":\"Later\",\"status\":\"todo\",\"tags\":[]}}\n{{\"id\":\"I0\",\"priority\":0,\"title\":\"{title}\",\"status\":\"{status}\",\"tags\":[\"cli\"]}}\n"
            ),
            "",
        );

        let output = cabi_in(dir.path(), &["--json", "next"]);
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!(
                "{{\"id\":\"I0\",\"priority\":0,\"title\":\"{title}\",\"status\":\"{status}\",\"tags\":[\"cli\"]}}\n"
            )
        );
    }
}

#[test]
fn next_human_prints_labeled_fields() {
    let dir = TempDir::with_docs("next-human");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next item","status":"doing","tags":["cli","core"]}"#,
            "\n",
        ),
        "",
    );

    let output = cabi_in(dir.path(), &["next"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "id: I0\npriority: 0\ntitle: Next item\nstatus: doing\ntags: cli, core\n"
    );
}

#[test]
fn next_errors_when_backlog_empty_or_missing_priority_zero() {
    let dir = TempDir::with_docs("next-no-zero");
    dir.write_docs("", "");
    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "priority 0");

    dir.write_docs(
        r#"{"id":"I0","priority":1,"title":"Not next","status":"todo","tags":[]}"#,
        "",
    );
    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "priority 0");
}

#[test]
fn next_errors_for_blocked_priority_zero_item() {
    let dir = TempDir::with_docs("next-blocked");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Blocked","status":"blocked","tags":[]}"#,
        "",
    );

    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "blocked");
}

#[test]
fn next_propagates_missing_and_malformed_backlog_errors() {
    let dir = TempDir::with_docs("next-missing");
    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "missing file");

    dir.write_docs(r#"{"id":"I0","priority":0"#, "");
    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "invalid JSON");

    let human = cabi_in(dir.path(), &["next"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(human.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert!(
        stderr.contains("invalid JSON"),
        "unexpected stderr: {stderr}"
    );
    assert!(
        !stderr.trim_start().starts_with('{'),
        "expected plain text: {stderr}"
    );
}

#[test]
fn next_does_not_modify_files() {
    let dir = TempDir::with_docs("next-readonly");
    let backlog = concat!(
        r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
        "\n",
    );
    dir.write_docs(backlog, "");
    let backlog_path = dir.path().join("docs/cabi_backlog.jsonl");
    let archive_path = dir.path().join("docs/cabi_archive.jsonl");
    let backlog_before = fs::read(&backlog_path).expect("read backlog before");
    let archive_before = fs::read(&archive_path).expect("read archive before");

    let output = cabi_in(dir.path(), &["--json", "next"]);
    assert!(output.status.success());

    assert_eq!(
        fs::read(&backlog_path).expect("read backlog after"),
        backlog_before
    );
    assert_eq!(
        fs::read(&archive_path).expect("read archive after"),
        archive_before
    );
}

#[test]
fn schema_prints_compact_json_describing_item_without_files() {
    let dir = TempDir::with_docs("schema-json");
    fs::remove_dir_all(dir.path().join("docs")).expect("remove docs dir");

    let output = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).expect("stdout is UTF-8");
    assert!(stdout.ends_with('\n'), "expected trailing newline");
    assert_eq!(stdout.matches('\n').count(), 1, "expected one compact line");
    assert!(!dir.path().join("docs").exists());

    let schema: serde_json::Value = serde_json::from_str(&stdout).expect("valid schema JSON");
    let properties = schema["properties"]
        .as_object()
        .expect("schema has properties");
    for field in ["id", "priority", "title", "status", "tags"] {
        assert!(
            properties.contains_key(field),
            "missing property {field}: {properties:?}"
        );
    }
    assert_eq!(schema["additionalProperties"], false);

    let status_property = &schema["properties"]["status"];
    let status_schema = if let Some(reference) = status_property["$ref"].as_str() {
        let pointer = reference
            .strip_prefix('#')
            .unwrap_or_else(|| panic!("unsupported ref: {reference}"));
        schema
            .pointer(pointer)
            .unwrap_or_else(|| panic!("unresolved ref: {reference}"))
    } else {
        status_property
    };
    let mut values: Vec<String> = Vec::new();
    if let Some(values_array) = status_schema["enum"].as_array() {
        values.extend(
            values_array
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string)),
        );
    }
    if let Some(variants) = status_schema["oneOf"].as_array() {
        for variant in variants {
            if let Some(value) = variant["const"].as_str() {
                values.push(value.to_string());
            }
        }
    }
    for status in ["todo", "doing", "blocked", "done"] {
        assert!(
            values.iter().any(|value| value == status),
            "missing status {status}: {values:?}"
        );
    }
}

#[test]
fn schema_human_is_pretty_and_matches_checked_in_docs_schema() {
    let dir = TempDir::with_docs("schema-human");
    let compact = cabi_in(dir.path(), &["--json", "schema"]);
    let pretty = cabi_in(dir.path(), &["schema"]);
    assert!(compact.status.success());
    assert!(pretty.status.success());
    assert!(pretty.stderr.is_empty());

    let pretty_text = String::from_utf8(pretty.stdout.clone()).expect("stdout is UTF-8");
    assert!(
        pretty_text.matches('\n').count() > 1,
        "expected indented multi-line JSON"
    );
    assert!(pretty_text.ends_with('\n'));
    let compact_value: serde_json::Value =
        serde_json::from_slice(&compact.stdout).expect("compact schema JSON");
    let pretty_value: serde_json::Value =
        serde_json::from_str(&pretty_text).expect("pretty schema JSON");
    assert_eq!(compact_value, pretty_value);

    let checked_in =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/schema.json"))
            .expect("read docs/schema.json");
    assert_eq!(pretty_text, checked_in);
}

#[test]
fn schema_leaves_existing_backlog_files_unchanged() {
    let dir = TempDir::with_docs("schema-readonly");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
            "\n",
        ),
        concat!(
            r#"{"id":"I1","priority":0,"title":"Done","status":"done","tags":[]}"#,
            "\n",
        ),
    );
    let backlog_path = dir.path().join("docs/cabi_backlog.jsonl");
    let archive_path = dir.path().join("docs/cabi_archive.jsonl");
    let backlog_before = fs::read(&backlog_path).expect("read backlog before");
    let archive_before = fs::read(&archive_path).expect("read archive before");

    let output = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(output.status.success());

    assert_eq!(
        fs::read(&backlog_path).expect("read backlog after"),
        backlog_before
    );
    assert_eq!(
        fs::read(&archive_path).expect("read archive after"),
        archive_before
    );
}

#[test]
fn custom_prefix_works_for_read_and_rejects_mismatched_ids() {
    let dir = TempDir::with_docs("custom-prefix-cli");
    dir.write_docs(
        concat!(
            r#"{"id":"T0","priority":0,"title":"Custom item","status":"todo","tags":["cli"]}"#,
            "\n",
        ),
        "",
    );
    dir.write_config(r#"{"issue_prefix":"T"}"#);

    let read = cabi_in(dir.path(), &["--json", "read", "T0"]);
    assert!(read.status.success());
    assert_eq!(
        String::from_utf8_lossy(&read.stdout),
        "{\"id\":\"T0\",\"priority\":0,\"title\":\"Custom item\",\"status\":\"todo\",\"tags\":[\"cli\"]}\n"
    );

    let mismatched_read = cabi_in(dir.path(), &["--json", "read", "I0"]);
    assert_json_error(&mismatched_read, "expected T<digits>");
}

#[test]
fn malformed_config_produces_runtime_errors_for_file_reading_commands() {
    let dir = TempDir::with_docs("malformed-config-runtime");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    dir.write_config(r#"{"issue_prefix":"I","unknown":true}"#);

    for args in [
        vec!["--json", "list"],
        vec!["--json", "next"],
        vec!["--json", "read", "I0"],
    ] {
        let output = cabi_in(dir.path(), &args);
        assert_json_error(&output, "unknown field");
    }

    for args in [vec!["list"], vec!["next"], vec!["read", "I0"]] {
        let output = cabi_in(dir.path(), &args);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains("docs/cabi_config.json"),
            "unexpected stderr: {stderr}"
        );
        assert!(
            !stderr.trim_start().starts_with('{'),
            "expected plain text: {stderr}"
        );
    }

    let validate = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(validate.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&validate.stdout).expect("validate stdout JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("docs/cabi_config.json"))),
        "expected config validation error, got: {errors:?}"
    );
}

#[test]
fn invalid_prefix_config_produces_runtime_errors_and_validation_errors() {
    let dir = TempDir::with_docs("invalid-prefix-config");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    dir.write_config(r#"{"issue_prefix":"bad prefix"}"#);

    assert_json_error(
        &cabi_in(dir.path(), &["--json", "list"]),
        "invalid issue_prefix",
    );
    let validate = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(validate.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&validate.stdout).expect("validate stdout JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("invalid issue_prefix"))),
        "expected invalid prefix error, got: {errors:?}"
    );
}

#[test]
fn schema_ignores_missing_and_malformed_config() {
    let fresh = TempDir::new("ignore-config-missing");
    let schema = cabi_in(fresh.path(), &["--json", "schema"]);
    assert!(schema.status.success());
    assert!(schema.stderr.is_empty());
    assert!(!fresh.path().join("docs").exists());

    let dir = TempDir::with_docs("schema-malformed-config");
    dir.write_config("{not json");
    let schema = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(schema.status.success());
    assert!(schema.stderr.is_empty());
    assert_json_error(
        &cabi_in(dir.path(), &["--json", "list"]),
        "docs/cabi_config.json",
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("docs/cabi_config.json")).expect("read config"),
        "{not json"
    );
    assert!(!dir.path().join("docs/cabi_backlog.jsonl").exists());
}

#[test]
fn list_and_read_include_proposed_items_with_null_priority() {
    let dir = TempDir::with_docs("proposed-list-read");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":null,"title":"Idea","status":"proposed","tags":["x"]}"#,
            "\n",
        ),
        "",
    );

    let list = cabi_in(dir.path(), &["--json", "list"]);
    assert!(list.status.success());
    assert_eq!(
        String::from_utf8_lossy(&list.stdout),
        concat!(
            r#"[{"id":"I0","priority":0,"title":"Next","status":"todo","tags":[]},"#,
            r#"{"id":"I1","priority":null,"title":"Idea","status":"proposed","tags":["x"]}]"#,
            "\n",
        )
    );

    let human = cabi_in(dir.path(), &["list"]);
    assert!(human.status.success());
    assert_eq!(
        String::from_utf8_lossy(&human.stdout),
        concat!(
            "| id  | priority | title | status   |\n",
            "| --- | -------- | ----- | -------- |\n",
            "| I0  | 0        | Next  | todo     |\n",
            "| I1  | null     | Idea  | proposed |\n",
        )
    );

    let read = cabi_in(dir.path(), &["--json", "read", "I1"]);
    assert!(read.status.success());
    assert_eq!(
        String::from_utf8_lossy(&read.stdout),
        "{\"id\":\"I1\",\"priority\":null,\"title\":\"Idea\",\"status\":\"proposed\",\"tags\":[\"x\"]}\n"
    );

    let read_human = cabi_in(dir.path(), &["read", "I1"]);
    assert!(read_human.status.success());
    assert_eq!(
        String::from_utf8_lossy(&read_human.stdout),
        "id: I1\npriority: null\ntitle: Idea\nstatus: proposed\ntags: x\n"
    );
}

#[test]
fn next_ignores_proposed_items_and_errors_when_only_proposed_exist() {
    let dir = TempDir::with_docs("next-proposed");
    dir.write_docs(
        concat!(
            r#"{"id":"I0","priority":null,"title":"Idea","status":"proposed","tags":[]}"#,
            "\n",
            r#"{"id":"I1","priority":0,"title":"Next","status":"todo","tags":[]}"#,
            "\n",
        ),
        "",
    );
    let output = cabi_in(dir.path(), &["--json", "next"]);
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8_lossy(&output.stdout),
        "{\"id\":\"I1\",\"priority\":0,\"title\":\"Next\",\"status\":\"todo\",\"tags\":[]}\n"
    );

    dir.write_docs(
        r#"{"id":"I0","priority":null,"title":"Idea","status":"proposed","tags":[]}"#,
        "",
    );
    assert_json_error(&cabi_in(dir.path(), &["--json", "next"]), "priority 0");
}

#[test]
fn schema_includes_proposed_status_and_nullable_priority() {
    let dir = TempDir::with_docs("schema-proposed");
    let output = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(output.status.success());
    let schema: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid schema JSON");

    let status_schema = schema["definitions"]["Status"]
        .as_object()
        .map(|_| &schema["definitions"]["Status"])
        .or_else(|| {
            schema["$defs"]["Status"]
                .as_object()
                .map(|_| &schema["$defs"]["Status"])
        })
        .expect("Status definition");
    let mut values = Vec::new();
    if let Some(variants) = status_schema["oneOf"].as_array() {
        for variant in variants {
            if let Some(value) = variant["const"].as_str() {
                values.push(value.to_string());
            }
        }
    }
    if let Some(values_array) = status_schema["enum"].as_array() {
        values.extend(
            values_array
                .iter()
                .filter_map(|value| value.as_str().map(ToString::to_string)),
        );
    }
    assert!(
        values.iter().any(|value| value == "proposed"),
        "missing proposed status: {values:?}"
    );

    let priority = &schema["properties"]["priority"];
    let permits_null = priority["type"]
        .as_array()
        .is_some_and(|types| types.iter().any(|t| t == "null"))
        || priority["anyOf"]
            .as_array()
            .is_some_and(|variants| variants.iter().any(|v| v["type"] == "null"));
    assert!(permits_null, "priority schema must permit null: {priority}");
}

#[test]
fn custom_paths_work_for_all_commands_and_config_flag_is_global() {
    let dir = TempDir::new("custom-paths");
    fs::create_dir_all(dir.path().join("config")).expect("create config dir");
    fs::write(
        dir.path().join("config/cabi.json"),
        r#"{
            "issue_prefix": "T",
            "backlog_path": "state/open.jsonl",
            "archive_path": "state/closed.jsonl",
            "plans_path": "work/items/<itemid>/"
        }"#,
    )
    .expect("write custom config");

    fs::create_dir_all(dir.path().join("state")).expect("create state dir");
    fs::write(
        dir.path().join("state/open.jsonl"),
        concat!(
            r#"{"id":"T0","priority":0,"title":"Custom item","status":"todo","tags":["x"]}"#,
            "\n",
        ),
    )
    .expect("write custom backlog");
    fs::write(
        dir.path().join("state/closed.jsonl"),
        concat!(
            r#"{"id":"T9","priority":0,"title":"Old item","status":"done","tags":[]}"#,
            "\n",
        ),
    )
    .expect("write custom archive");
    dir.write_details_at("work/items/T0", "Custom details for T0.\n");
    dir.write_details_at("work/items/T9", "Custom details for T9.\n");

    let validate = cabi_in(
        dir.path(),
        &["--json", "validate", "--config", "config/cabi.json"],
    );
    assert!(validate.status.success());
    assert_eq!(
        String::from_utf8_lossy(&validate.stdout),
        "{\"valid\":true}\n"
    );

    let list = cabi_in(
        dir.path(),
        &["--json", "--config", "config/cabi.json", "list"],
    );
    assert!(list.status.success());
    assert!(
        String::from_utf8_lossy(&list.stdout).contains(r#""id":"T0""#),
        "unexpected list: {}",
        String::from_utf8_lossy(&list.stdout)
    );

    let next = cabi_in(
        dir.path(),
        &["--json", "next", "--config", "config/cabi.json"],
    );
    assert!(next.status.success());
    assert_eq!(
        String::from_utf8_lossy(&next.stdout),
        "{\"id\":\"T0\",\"priority\":0,\"title\":\"Custom item\",\"status\":\"todo\",\"tags\":[\"x\"]}\n"
    );

    let read = cabi_in(
        dir.path(),
        &["--json", "--config", "config/cabi.json", "read", "T9"],
    );
    assert!(read.status.success());
    assert!(
        String::from_utf8_lossy(&read.stdout).contains(r#""status":"done""#),
        "unexpected read: {}",
        String::from_utf8_lossy(&read.stdout)
    );

    assert!(!dir.path().join("docs").exists());
}

#[test]
fn custom_config_errors_use_config_path() {
    let dir = TempDir::new("custom-config-errors");
    fs::create_dir_all(dir.path().join("meta")).expect("create meta dir");
    fs::write(dir.path().join("meta/cabi.json"), "{bad").expect("write malformed config");

    let list = cabi_in(
        dir.path(),
        &["--json", "--config", "meta/cabi.json", "list"],
    );
    assert_json_error(&list, "meta/cabi.json");

    let human = cabi_in(dir.path(), &["--config", "meta/cabi.json", "list"]);
    assert_eq!(human.status.code(), Some(1));
    assert!(human.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&human.stderr);
    assert!(
        stderr.contains("meta/cabi.json"),
        "unexpected stderr: {stderr}"
    );

    let validate = cabi_in(
        dir.path(),
        &["--json", "--config", "meta/cabi.json", "validate"],
    );
    assert_eq!(validate.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&validate.stdout).expect("validate stdout JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("meta/cabi.json"))),
        "expected custom config path in validation errors, got: {errors:?}"
    );
}

#[test]
fn schema_ignores_custom_config_path_and_missing_custom_config_uses_defaults() {
    let dir = TempDir::new("custom-config-defaults");
    fs::create_dir_all(dir.path().join("meta")).expect("create meta dir");
    fs::write(dir.path().join("meta/bad.json"), "{bad").expect("write malformed config");

    let schema = cabi_in(
        dir.path(),
        &["--json", "--config", "meta/bad.json", "schema"],
    );
    assert!(schema.status.success());
    assert!(schema.stderr.is_empty());

    fs::create_dir_all(dir.path().join("docs")).expect("create docs dir");
    fs::write(
        dir.path().join("docs/cabi_backlog.jsonl"),
        concat!(
            r#"{"id":"I0","priority":0,"title":"Default","status":"todo","tags":[]}"#,
            "\n",
        ),
    )
    .expect("write default backlog");
    fs::write(dir.path().join("docs/cabi_archive.jsonl"), "").expect("write default archive");
    let list = cabi_in(
        dir.path(),
        &["--json", "--config", "meta/missing.json", "list"],
    );
    assert!(list.status.success());
    assert!(
        String::from_utf8_lossy(&list.stdout).contains(r#""id":"I0""#),
        "unexpected list: {}",
        String::from_utf8_lossy(&list.stdout)
    );
    assert!(!dir.path().join("meta/missing.json").exists());
}

#[test]
fn validate_reports_errors_at_configured_paths() {
    let dir = TempDir::new("custom-validate-errors");
    fs::create_dir_all(dir.path().join("state")).expect("create state dir");
    fs::write(
        dir.path().join("cabi.json"),
        r#"{"backlog_path":"state/open.jsonl","archive_path":"state/closed.jsonl"}"#,
    )
    .expect("write config");
    fs::write(dir.path().join("state/open.jsonl"), "{bad\n").expect("write bad backlog");
    fs::write(dir.path().join("state/closed.jsonl"), "").expect("write archive");

    let output = cabi_in(dir.path(), &["--json", "--config", "cabi.json", "validate"]);
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("validate stdout JSON");
    assert_eq!(value["valid"], false);
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("state/open.jsonl"))),
        "expected configured backlog path in errors, got: {errors:?}"
    );
}

#[test]
fn validate_requires_non_empty_regular_details_files_for_all_items() {
    let dir = TempDir::with_docs("validate-details-cli");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Open","status":"todo","tags":[]}"#,
        r#"{"id":"I1","priority":0,"title":"Archived","status":"done","tags":[]}"#,
    );

    // schema does not require details files.
    let schema = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(schema.status.success());

    let missing = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(missing.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&missing.stdout).expect("validate stdout JSON");
    let errors = value["errors"].as_array().expect("errors array");
    for needle in [
        "I0",
        "docs/plans/I0/details.md",
        "I1",
        "docs/plans/I1/details.md",
        "missing details file",
    ] {
        assert!(
            errors
                .iter()
                .any(|error| error.as_str().is_some_and(|text| text.contains(needle))),
            "expected error containing {needle:?}, got: {errors:?}"
        );
    }

    dir.write_details("I0", "Open details.\n");
    dir.write_details("I1", "\n \t\r\n");
    let blank = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(blank.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&blank.stdout).expect("validate stdout JSON");
    let errors = value["errors"].as_array().expect("errors array");
    assert_eq!(errors.len(), 1, "got: {errors:?}");
    assert!(errors[0].as_str().expect("error string").contains("blank"));
    assert!(
        errors[0]
            .as_str()
            .expect("error string")
            .contains("docs/plans/I1/details.md")
    );

    fs::remove_file(dir.path().join("docs/plans/I1/details.md")).expect("remove details file");
    fs::create_dir(dir.path().join("docs/plans/I1/details.md")).expect("create details dir");
    let non_file = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(non_file.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&non_file.stdout).expect("validate stdout JSON");
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors.iter().any(|error| error
            .as_str()
            .is_some_and(|text| text.contains("not a regular file"))),
        "got: {errors:?}"
    );

    fs::remove_dir(dir.path().join("docs/plans/I1/details.md")).expect("remove details dir");
    dir.write_details("I1", "Archived details.\n");
    let valid = cabi_in(dir.path(), &["--json", "validate"]);
    assert!(valid.status.success());
    assert_eq!(String::from_utf8_lossy(&valid.stdout), "{\"valid\":true}\n");
}

#[test]
fn invalid_path_config_fails_validate_and_file_commands_while_schema_ignores_config() {
    let dir = TempDir::with_docs("invalid-path-config-cli");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );
    dir.write_details("I0", "Details.\n");
    dir.write_config(r#"{"backlog_path":"state/open.jsonl","archive_path":"state/./open.jsonl"}"#);

    for args in [
        vec!["--json", "validate"],
        vec!["--json", "list"],
        vec!["--json", "next"],
        vec!["--json", "read", "I0"],
    ] {
        let output = cabi_in(dir.path(), &args);
        if args == ["--json", "validate"] {
            assert_eq!(output.status.code(), Some(1));
            let value: serde_json::Value =
                serde_json::from_slice(&output.stdout).expect("validate stdout JSON");
            assert_eq!(value["valid"], false);
            let errors = value["errors"].as_array().expect("errors array");
            assert!(
                errors.iter().any(|error| error
                    .as_str()
                    .is_some_and(|text| text.contains("must not resolve to the same path"))),
                "got: {errors:?}"
            );
        } else {
            assert_json_error(&output, "must not resolve to the same path");
        }
    }

    let schema = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(schema.status.success());
    assert!(schema.stderr.is_empty());

    dir.write_config(r#"{"plans_path":"docs/plans/"}"#);
    let validate = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(validate.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&validate.stdout).expect("validate stdout JSON");
    let errors = value["errors"].as_array().expect("errors array");
    assert!(
        errors
            .iter()
            .any(|error| error.as_str().is_some_and(|text| text.contains("<itemid>"))),
        "got: {errors:?}"
    );
    assert_json_error(&cabi_in(dir.path(), &["--json", "list"]), "<itemid>");
}

#[test]
fn schema_title_has_non_empty_and_max_length_bounds() {
    let dir = TempDir::with_docs("schema-title-bounds");
    let output = cabi_in(dir.path(), &["--json", "schema"]);
    assert!(output.status.success());
    let schema: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("valid schema JSON");
    let title = &schema["properties"]["title"];
    assert_eq!(title["minLength"], 1, "title schema: {title}");
    assert_eq!(title["maxLength"], 60, "title schema: {title}");
}

#[test]
fn validate_reports_non_regular_backlog_and_archive_files() {
    let dir = TempDir::with_docs("validate-non-regular");
    fs::create_dir(dir.path().join("docs/cabi_backlog.jsonl")).expect("create backlog dir");
    fs::create_dir(dir.path().join("docs/cabi_archive.jsonl")).expect("create archive dir");

    let output = cabi_in(dir.path(), &["--json", "validate"]);
    assert_eq!(output.status.code(), Some(1));
    let value: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("validate stdout JSON");
    let errors = value["errors"].as_array().expect("errors array");
    assert_eq!(errors.len(), 2, "got: {errors:?}");
    assert!(
        errors
            .iter()
            .any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("cabi_backlog.jsonl")
                    && text.contains("not a regular file")))
    );
    assert!(
        errors
            .iter()
            .any(|error| error
                .as_str()
                .is_some_and(|text| text.contains("cabi_archive.jsonl")
                    && text.contains("not a regular file")))
    );
}

#[test]
fn custom_config_path_collision_fails_validate_and_runtime_loading() {
    let dir = TempDir::with_docs("custom-config-collision-cli");
    dir.write_docs(
        r#"{"id":"I0","priority":0,"title":"Item","status":"todo","tags":[]}"#,
        "",
    );
    dir.write_details("I0", "Details.\n");
    fs::create_dir_all(dir.path().join("meta")).expect("create meta dir");
    fs::write(
        dir.path().join("meta/cabi.json"),
        r#"{"backlog_path":"meta/./cabi.json"}"#,
    )
    .expect("write config");

    for args in [
        vec!["--json", "--config", "meta/cabi.json", "validate"],
        vec!["--json", "--config", "meta/cabi.json", "list"],
        vec!["--json", "--config", "meta/cabi.json", "next"],
    ] {
        let output = cabi_in(dir.path(), &args);
        assert_eq!(output.status.code(), Some(1), "args: {args:?}");
        if args.contains(&"validate") {
            let value: serde_json::Value =
                serde_json::from_slice(&output.stdout).expect("validate stdout JSON");
            let errors = value["errors"].as_array().expect("errors array");
            assert!(
                errors
                    .iter()
                    .any(|error| error.as_str().is_some_and(|text| {
                        text.contains("config path and backlog_path")
                            && text.contains("must not resolve to the same path")
                    })),
                "got: {errors:?}"
            );
        } else {
            assert_json_error(&output, "config path and backlog_path");
        }
    }
}
