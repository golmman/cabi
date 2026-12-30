use std::fs;
use std::path::Path;

fn read_doc(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

#[test]
fn readme_documents_cli_surface_paths_and_schema() {
    let readme = read_doc("README.md");
    for subcommand in ["validate", "next", "read", "list", "schema"] {
        assert!(
            readme.contains(subcommand),
            "README missing subcommand {subcommand}"
        );
    }
    for removed in ["cabi init", "cabi transition", "`init`", "`transition`"] {
        assert!(
            !readme.contains(removed),
            "README should not mention removed command token {removed}"
        );
    }
    for token in [
        "--json",
        "docs/cabi_backlog.jsonl",
        "docs/cabi_archive.jsonl",
        "docs/schema.json",
    ] {
        assert!(readme.contains(token), "README missing {token}");
    }
}

#[test]
fn readme_documents_installation_upgrade_and_uninstall() {
    let readme = read_doc("README.md");
    assert!(
        readme.contains("## Installation"),
        "README missing Installation section"
    );
    for token in [
        "cargo install cabi",
        "cargo install --path .",
        "cargo install --git",
        "cargo uninstall cabi",
    ] {
        assert!(
            readme.contains(token),
            "README missing install instruction {token}"
        );
    }
    assert!(
        readme.contains("Upgrade"),
        "README missing upgrade instructions"
    );
    assert!(
        readme.contains("Uninstall"),
        "README missing uninstall instructions"
    );
}

#[test]
fn cargo_manifest_has_crates_io_metadata() {
    let manifest = read_doc("Cargo.toml");
    for field in [
        "description =",
        "repository =",
        "readme =",
        "keywords =",
        "categories =",
    ] {
        assert!(
            manifest.contains(field),
            "Cargo.toml missing crates.io metadata field {field}"
        );
    }
}

#[test]
fn cargo_manifest_excludes_project_local_files_from_packages() {
    let manifest = read_doc("Cargo.toml");
    for excluded in [
        "docs/notes",
        "docs/plans",
        "docs/cabi_backlog.jsonl",
        "docs/cabi_archive.jsonl",
        "docs/cabi_config.json",
    ] {
        assert!(
            manifest.contains(&format!("\"{excluded}\"")),
            "Cargo.toml exclude list missing {excluded}"
        );
    }
}

#[test]
fn agents_documents_commands_validation_and_workflow_terms() {
    let agents = read_doc("AGENTS.md");
    for subcommand in ["validate", "next", "read", "list", "schema"] {
        assert!(
            agents.contains(subcommand),
            "AGENTS.md missing subcommand {subcommand}"
        );
    }
    for removed in ["cabi init", "cabi transition", "`init`", "`transition`"] {
        assert!(
            !agents.contains(removed),
            "AGENTS.md should not mention removed command token {removed}"
        );
    }
    for token in [
        "--json",
        "cabi validate",
        "docs/plans/<itemid>/",
        "plan<N>.md",
        "report<N>.md",
        "Refinement",
        "Drafting",
        "Execution",
        "Brainstorming",
    ] {
        assert!(agents.contains(token), "AGENTS.md missing {token}");
    }
}

#[test]
fn readme_documents_read_only_cli_and_manual_bootstrap_steps() {
    let readme = read_doc("README.md");
    assert!(
        readme.contains("Bootstrap a project"),
        "README missing bootstrap section"
    );
    for token in [
        "AGENTS.md",
        "docs/plans/",
        "details.md",
        "plan<N>.md",
        "report<N>.md",
        "read-only",
        "manually",
        "Manual backlog edits",
        "cabi validate",
    ] {
        assert!(readme.contains(token), "README missing {token}");
    }
    assert!(
        readme.contains("no command creates or modifies"),
        "README should state the CLI is read-only"
    );
    let agents = read_doc("AGENTS.md");
    assert!(
        agents.contains("`cabi` is read-only"),
        "AGENTS.md should state the CLI is read-only"
    );
    assert!(
        agents.contains("edit the backlog, archive and config files manually"),
        "AGENTS.md should require manual edits"
    );
}

#[test]
fn docs_document_config_file_and_default_prefix() {
    for (name, doc) in [
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        for token in [
            "docs/cabi_config.json",
            "issue_prefix",
            "default `I`",
            "ASCII letters",
            "digits",
            "-",
            "_",
        ] {
            assert!(
                doc.contains(token),
                "{name} missing config documentation token {token:?}"
            );
        }
    }
}

#[test]
fn docs_document_proposed_status_and_null_priority_rules() {
    for (name, doc) in [
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        for token in [
            "proposed",
            "priority: null",
            "nullable",
            "non-proposed",
            "leaving `proposed`",
        ] {
            assert!(
                doc.contains(token),
                "{name} missing proposed-status documentation token {token:?}"
            );
        }
    }
}

#[test]
fn docs_document_configurable_paths_and_config_flag() {
    for (name, doc) in [
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        for token in [
            "backlog_path",
            "archive_path",
            "plans_path",
            "docs/plans/<itemid>/",
            "--config",
            "docs/cabi_config.json",
            "docs/cabi_backlog.jsonl",
            "docs/cabi_archive.jsonl",
        ] {
            assert!(
                doc.contains(token),
                "{name} missing configurable-path documentation token {token:?}"
            );
        }
    }
}

#[test]
fn docs_document_path_validation_and_required_details_files() {
    for (name, doc) in [
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        let normalized = doc.split_whitespace().collect::<Vec<_>>().join(" ");
        for token in [
            "details.md",
            "regular file",
            "blank",
            "non-empty",
            "NUL",
            "the same path",
            "exactly once",
            "item details files",
        ] {
            assert!(
                normalized.contains(token),
                "{name} missing path/details validation token {token:?}"
            );
        }
    }
}

#[test]
fn docs_document_human_default_json_flag_and_markdown_list() {
    for (name, doc) in [
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        for token in ["--json", "human-readable by default"] {
            assert!(
                doc.contains(token),
                "{name} missing output-mode documentation token {token:?}"
            );
        }
        assert!(
            !doc.contains("--human"),
            "{name} should not mention removed --human flag"
        );
    }
    let readme = read_doc("README.md");
    for token in ["markdown table", "no tags", "aligned"] {
        assert!(
            readme.contains(token),
            "README missing list table documentation token {token:?}"
        );
    }
}

#[test]
fn changelog_documents_releases_and_current_version() {
    let changelog = read_doc("CHANGELOG.md");
    for token in [
        "0.7.0",
        "0.6.0",
        "0.5.0",
        "0.4.0",
        "0.3.0",
        "0.2.0",
        "0.1.0",
        "--json",
        "markdown table",
        "read-only",
        "PRD.md",
        "changelog",
        "stricter validation",
        "contiguous",
    ] {
        assert!(changelog.contains(token), "CHANGELOG.md missing {token:?}");
    }
}

#[test]
fn docs_document_strict_validation_and_optional_plans() {
    for (name, doc) in [
        ("PRD.md", read_doc("PRD.md")),
        ("README.md", read_doc("README.md")),
        ("AGENTS.md", read_doc("AGENTS.md")),
    ] {
        let normalized = doc
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase();
        for token in [
            "contiguous",
            "exempt",
            "historical priorities",
            "non-empty/non-blank",
            "regular file",
            "config path",
            "the same path",
            "never reuse",
            "ordering",
            "contiguity",
            "details.md",
            "plan<N>.md",
            "optional",
            "at least one plan",
        ] {
            assert!(
                normalized.contains(&token.to_lowercase()),
                "{name} missing strict validation documentation token {token:?}"
            );
        }
    }
}
