use std::process::{Command, Output};

fn cabi(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cabi"))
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
    assert_stub(&cabi(&["--human", "validate"]));
    assert_stub(&cabi(&["validate", "--human"]));
}

#[test]
fn commands_reach_stubs() {
    assert_stub(&cabi(&["read", "I0"]));
    assert_stub(&cabi(&["transition", "I0", "doing"]));
    assert_stub(&cabi(&["schema"]));
    assert_stub(&cabi(&["list"]));
    assert_stub(&cabi(&["next"]));
    assert_stub(&cabi(&["validate"]));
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
