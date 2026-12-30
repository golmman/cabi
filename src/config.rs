use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use serde::Deserialize;

/// Default path of the optional project config file, relative to the current directory.
pub const CONFIG_PATH: &str = "docs/cabi_config.json";
/// Default path of the open backlog file, relative to the current directory.
pub const DEFAULT_BACKLOG_PATH: &str = "docs/cabi_backlog.jsonl";
/// Default path of the archive file, relative to the current directory.
pub const DEFAULT_ARCHIVE_PATH: &str = "docs/cabi_archive.jsonl";
/// Default item plans directory template, relative to the current directory.
pub const DEFAULT_PLANS_PATH: &str = "docs/plans/<itemid>/";
/// Default item id prefix when the config file or field is missing.
pub const DEFAULT_PREFIX: &str = "I";

/// Project configuration loaded from the optional config file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Prefix used for item ids.
    #[serde(default = "default_prefix")]
    pub issue_prefix: String,
    /// Path to the open backlog JSONL file.
    #[serde(default = "default_backlog_path")]
    pub backlog_path: String,
    /// Path to the archive JSONL file.
    #[serde(default = "default_archive_path")]
    pub archive_path: String,
    /// Item plans directory template containing `<itemid>`.
    #[serde(default = "default_plans_path")]
    pub plans_path: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            issue_prefix: default_prefix(),
            backlog_path: default_backlog_path(),
            archive_path: default_archive_path(),
            plans_path: default_plans_path(),
        }
    }
}

fn default_prefix() -> String {
    DEFAULT_PREFIX.to_string()
}

fn default_backlog_path() -> String {
    DEFAULT_BACKLOG_PATH.to_string()
}

fn default_archive_path() -> String {
    DEFAULT_ARCHIVE_PATH.to_string()
}

fn default_plans_path() -> String {
    DEFAULT_PLANS_PATH.to_string()
}

/// Paths resolved from the project config.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPaths {
    pub backlog: PathBuf,
    pub archive: PathBuf,
    pub plans: String,
}

impl ProjectPaths {
    /// Resolve project paths from a config.
    pub fn from_config(config: &Config) -> Self {
        Self {
            backlog: PathBuf::from(&config.backlog_path),
            archive: PathBuf::from(&config.archive_path),
            plans: config.plans_path.clone(),
        }
    }

    /// Resolve the plans directory for `item_id` by replacing `<itemid>`.
    pub fn plans_for(&self, item_id: &str) -> PathBuf {
        PathBuf::from(self.plans.replace("<itemid>", item_id))
    }
}

impl Default for ProjectPaths {
    fn default() -> Self {
        Self::from_config(&Config::default())
    }
}

/// Errors returned while loading or parsing the project config.
#[derive(Debug)]
pub struct ConfigError {
    path: PathBuf,
    message: String,
}

impl ConfigError {
    fn new(path: &Path, message: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            message: message.into(),
        }
    }

    /// Path of the config file that caused the error.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Error message without the config path prefix.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

impl Error for ConfigError {}

/// Parse and validate config JSON content.
pub fn parse_config(content: &str) -> Result<Config, ConfigError> {
    parse_config_at(Path::new(CONFIG_PATH), content)
}

fn parse_config_at(path: &Path, content: &str) -> Result<Config, ConfigError> {
    let config: Config = serde_json::from_str(content)
        .map_err(|error| ConfigError::new(path, format!("invalid config JSON: {error}")))?;
    validate_prefix(&config.issue_prefix).map_err(|message| ConfigError::new(path, message))?;
    validate_config_paths(&config, path).map_err(|message| ConfigError::new(path, message))?;
    Ok(config)
}

fn validate_config_paths(config: &Config, config_path: &Path) -> Result<(), String> {
    validate_file_path("backlog_path", &config.backlog_path)?;
    validate_file_path("archive_path", &config.archive_path)?;
    validate_plans_path(&config.plans_path)?;

    let config_path = normalize_path(config_path);
    let backlog = normalize_path(Path::new(&config.backlog_path));
    let archive = normalize_path(Path::new(&config.archive_path));
    if backlog == archive {
        return Err(
            "invalid path settings: backlog_path and archive_path must not resolve to the same path"
                .to_string(),
        );
    }
    if config_path == backlog {
        return Err(
            "invalid path settings: config path and backlog_path must not resolve to the same path"
                .to_string(),
        );
    }
    if config_path == archive {
        return Err(
            "invalid path settings: config path and archive_path must not resolve to the same path"
                .to_string(),
        );
    }
    Ok(())
}

fn validate_file_path(field: &str, value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err(format!("invalid {field}: must not be empty"));
    }
    if value.as_bytes().contains(&0) {
        return Err(format!("invalid {field}: must not contain NUL bytes"));
    }
    let path = Path::new(value);
    if path.file_name().is_none_or(|name| name.is_empty()) {
        return Err(format!(
            "invalid {field} {value:?}: must have a non-empty filename component"
        ));
    }
    Ok(())
}

fn validate_plans_path(value: &str) -> Result<(), String> {
    if value.is_empty() {
        return Err("invalid plans_path: must not be empty".to_string());
    }
    if value.as_bytes().contains(&0) {
        return Err("invalid plans_path: must not contain NUL bytes".to_string());
    }
    if value.matches("<itemid>").count() != 1 {
        return Err(format!(
            "invalid plans_path {value:?}: must contain the <itemid> placeholder exactly once"
        ));
    }
    Ok(())
}

fn validate_config_path(path: &Path) -> Result<(), String> {
    if path.as_os_str().is_empty() {
        return Err("invalid config path: must not be empty".to_string());
    }
    if path.as_os_str().as_encoded_bytes().contains(&0) {
        return Err("invalid config path: must not contain NUL bytes".to_string());
    }
    if path.file_name().is_none_or(|name| name.is_empty()) {
        return Err(format!(
            "invalid config path {:?}: must have a non-empty filename component",
            path.display()
        ));
    }
    Ok(())
}

fn normalize_path(path: &Path) -> PathBuf {
    let mut normalized = PathBuf::new();
    for component in path.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => match normalized.components().next_back() {
                Some(Component::Normal(_)) => {
                    normalized.pop();
                }
                Some(Component::RootDir) | Some(Component::Prefix(_)) => {}
                _ => normalized.push(component.as_os_str()),
            },
            Component::Normal(part) => normalized.push(part),
        }
    }
    normalized
}

fn validate_prefix(prefix: &str) -> Result<(), String> {
    if prefix.is_empty() {
        return Err("invalid issue_prefix: must not be empty".to_string());
    }
    if !prefix
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
    {
        return Err(format!(
            "invalid issue_prefix {prefix:?}: expected ASCII letters, digits, '-' or '_'"
        ));
    }
    Ok(())
}

/// Load the config from the default path, defaulting when the file is missing.
pub fn load_config() -> Result<Config, ConfigError> {
    load_config_from(CONFIG_PATH)
}

/// Load the config from an explicit path, defaulting when the file is missing.
pub fn load_config_from(path: impl AsRef<Path>) -> Result<Config, ConfigError> {
    let path = path.as_ref();
    validate_config_path(path).map_err(|message| ConfigError::new(path, message))?;
    match fs::read_to_string(path) {
        Ok(content) => parse_config_at(path, &content),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let config = Config::default();
            validate_config_paths(&config, path)
                .map_err(|message| ConfigError::new(path, message))?;
            Ok(config)
        }
        Err(error) => Err(ConfigError::new(path, format!("I/O error: {error}"))),
    }
}

/// Check that `id` has the format `<prefix><digits>` without leading zeros.
pub fn validate_id(id: &str, prefix: &str) -> bool {
    let Some(digits) = id.strip_prefix(prefix) else {
        return false;
    };
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return false;
    }
    if digits.len() > 1 && digits.starts_with('0') {
        return false;
    }
    true
}

/// Human-readable id format expectation for the given prefix.
pub fn id_format_error(prefix: &str) -> String {
    format!("expected {prefix}<digits> without leading zeros")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_file_defaults_to_i() {
        let config = load_config_from("/nonexistent/cabi_config.json").expect("default config");
        assert_eq!(config, Config::default());
        assert_eq!(config.issue_prefix, "I");
    }

    #[test]
    fn missing_issue_prefix_defaults_to_i() {
        let config = parse_config("{}").expect("default field");
        assert_eq!(config.issue_prefix, "I");
    }

    #[test]
    fn custom_valid_prefixes_are_accepted() {
        for prefix in ["T", "BUG_", "a-b", "abc123"] {
            let config =
                parse_config(&format!(r#"{{"issue_prefix":"{prefix}"}}"#)).expect("valid prefix");
            assert_eq!(config.issue_prefix, prefix);
        }
    }

    #[test]
    fn invalid_prefixes_are_rejected() {
        for content in [
            r#"{"issue_prefix":""}"#,
            r#"{"issue_prefix":"has space"}"#,
            r#"{"issue_prefix":"bad!"}"#,
            r#"{"issue_prefix":"é"}"#,
        ] {
            let error = parse_config(content).expect_err("invalid prefix must fail");
            assert!(
                error.to_string().contains("invalid issue_prefix"),
                "unexpected error: {error}"
            );
        }
    }

    #[test]
    fn malformed_json_and_unknown_fields_are_rejected() {
        let malformed = parse_config("{").expect_err("malformed JSON must fail");
        assert!(malformed.to_string().contains("invalid config JSON"));

        let unknown =
            parse_config(r#"{"issue_prefix":"I","other":1}"#).expect_err("unknown field must fail");
        assert!(unknown.to_string().contains("unknown field"));
    }

    #[test]
    fn id_validation_uses_configured_prefix() {
        assert!(validate_id("I0", "I"));
        assert!(validate_id("I12", "I"));
        assert!(validate_id("T0", "T"));
        assert!(validate_id("BUG_7", "BUG_"));
        assert!(!validate_id("I0", "T"));
        assert!(!validate_id("T01", "T"));
        assert!(!validate_id("T", "T"));
        assert!(!validate_id("T-1", "T"));
    }

    #[test]
    fn defaults_include_paths() {
        let config = parse_config("{}").expect("default config");
        assert_eq!(config.backlog_path, "docs/cabi_backlog.jsonl");
        assert_eq!(config.archive_path, "docs/cabi_archive.jsonl");
        assert_eq!(config.plans_path, "docs/plans/<itemid>/");

        let paths = ProjectPaths::from_config(&config);
        assert_eq!(paths.backlog, PathBuf::from("docs/cabi_backlog.jsonl"));
        assert_eq!(paths.archive, PathBuf::from("docs/cabi_archive.jsonl"));
        assert_eq!(paths.plans_for("I0"), PathBuf::from("docs/plans/I0/"));
    }

    #[test]
    fn custom_paths_and_partial_fields_are_loaded() {
        let config = parse_config(
            r#"{
                "issue_prefix": "T",
                "backlog_path": "state/open.jsonl",
                "archive_path": "/tmp/archive.jsonl"
            }"#,
        )
        .expect("custom paths");
        assert_eq!(config.issue_prefix, "T");
        assert_eq!(config.backlog_path, "state/open.jsonl");
        assert_eq!(config.archive_path, "/tmp/archive.jsonl");
        assert_eq!(config.plans_path, "docs/plans/<itemid>/");

        let paths = ProjectPaths::from_config(&config);
        assert_eq!(paths.backlog, PathBuf::from("state/open.jsonl"));
        assert_eq!(paths.archive, PathBuf::from("/tmp/archive.jsonl"));

        let custom_plans =
            parse_config(r#"{"plans_path":"work/items/<itemid>"}"#).expect("custom plans path");
        let paths = ProjectPaths::from_config(&custom_plans);
        assert_eq!(paths.plans_for("X12"), PathBuf::from("work/items/X12"));
    }

    #[test]
    fn invalid_path_settings_are_rejected_without_requiring_files() {
        let invalid_settings = [
            (r#"{"backlog_path":""}"#, "invalid backlog_path"),
            (r#"{"backlog_path":"/"}"#, "filename component"),
            (r#"{"backlog_path":"."}"#, "filename component"),
            (r#"{"archive_path":""}"#, "invalid archive_path"),
            (r#"{"archive_path":"/"}"#, "filename component"),
            (r#"{"backlog_path":"bad\u0000path"}"#, "NUL"),
            (r#"{"archive_path":"bad\u0000path"}"#, "NUL"),
            (r#"{"plans_path":""}"#, "invalid plans_path"),
            (r#"{"plans_path":"docs/plans/"}"#, "<itemid>"),
            (r#"{"plans_path":"docs/<itemid>/<itemid>/"}"#, "<itemid>"),
            (r#"{"plans_path":"docs/bad\u0000/<itemid>"}"#, "NUL"),
        ];
        for (content, needle) in invalid_settings {
            let error = parse_config(content).expect_err("invalid path setting must fail");
            assert!(
                error.to_string().contains(needle),
                "expected {needle:?} in error for {content}: {error}"
            );
        }
    }

    #[test]
    fn backlog_and_archive_path_collisions_are_rejected() {
        for content in [
            r#"{"backlog_path":"docs/items.jsonl","archive_path":"docs/items.jsonl"}"#,
            r#"{"backlog_path":"docs/items.jsonl","archive_path":"./docs/items.jsonl"}"#,
            r#"{"backlog_path":"docs/items.jsonl","archive_path":"docs/tmp/../items.jsonl"}"#,
            r#"{"backlog_path":"/var/items.jsonl","archive_path":"/var/./items.jsonl"}"#,
        ] {
            let error = parse_config(content).expect_err("colliding paths must fail");
            assert!(
                error
                    .to_string()
                    .contains("must not resolve to the same path"),
                "unexpected error for {content}: {error}"
            );
        }
    }

    #[test]
    fn config_path_collisions_are_rejected_lexically() {
        for (config_path, content, field) in [
            (
                "docs/cabi_config.json",
                r#"{"backlog_path":"docs/cabi_config.json"}"#,
                "backlog_path",
            ),
            (
                "meta/./cabi.json",
                r#"{"backlog_path":"meta/../meta/cabi.json"}"#,
                "backlog_path",
            ),
            (
                "meta/cabi.json",
                r#"{"archive_path":"meta/./cabi.json"}"#,
                "archive_path",
            ),
        ] {
            let error = parse_config_at(Path::new(config_path), content)
                .expect_err("config path collision must fail");
            assert!(
                error
                    .to_string()
                    .contains(&format!("config path and {field}")),
                "unexpected error for {config_path}: {error}"
            );
            assert!(
                error
                    .to_string()
                    .contains("must not resolve to the same path")
            );
        }
    }

    #[test]
    fn default_config_path_colliding_with_default_backlog_is_rejected() {
        let error =
            validate_config_paths(&Config::default(), Path::new("docs/./cabi_backlog.jsonl"))
                .expect_err("config path must not collide with backlog");
        assert_eq!(
            error,
            "invalid path settings: config path and backlog_path must not resolve to the same path"
        );
    }

    #[test]
    fn valid_custom_paths_do_not_require_files_to_exist() {
        let config = parse_config(
            r#"{
                "backlog_path": "state/open.jsonl",
                "archive_path": "state/../state/closed.jsonl",
                "plans_path": "work/items/<itemid>/"
            }"#,
        )
        .expect("valid path settings");
        let paths = ProjectPaths::from_config(&config);
        assert_eq!(paths.backlog, PathBuf::from("state/open.jsonl"));
        assert_eq!(paths.archive, PathBuf::from("state/../state/closed.jsonl"));
        assert_eq!(paths.plans_for("I7"), PathBuf::from("work/items/I7/"));
    }

    #[test]
    fn invalid_selected_config_paths_are_rejected_before_reading() {
        for path in [
            PathBuf::from(""),
            PathBuf::from("/"),
            PathBuf::from("."),
            PathBuf::from("bad\0config.json"),
        ] {
            let error = load_config_from(&path).expect_err("invalid config path must fail");
            assert_eq!(error.path(), path.as_path());
            assert!(
                error.message().contains("invalid config path"),
                "unexpected message for {path:?}: {error}"
            );
        }
    }

    #[test]
    fn load_config_from_uses_requested_path_and_defaults_when_missing() {
        let dir = std::env::temp_dir().join(format!(
            "cabi-config-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join("custom.json");
        assert_eq!(
            load_config_from(&path).expect("missing config defaults"),
            Config::default()
        );
        fs::write(&path, r#"{"backlog_path":"b.jsonl"}"#).expect("write config");
        let config = load_config_from(&path).expect("custom config");
        assert_eq!(config.backlog_path, "b.jsonl");
        let _ = fs::remove_dir_all(&dir);
    }
}
