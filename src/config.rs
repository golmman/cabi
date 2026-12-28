use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Path of the optional project config file, relative to the current directory.
pub const CONFIG_PATH: &str = "docs/cabi_config.json";
/// Default item id prefix when the config file or field is missing.
pub const DEFAULT_PREFIX: &str = "I";

/// Project configuration loaded from `docs/cabi_config.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Prefix used for item ids.
    #[serde(default = "default_prefix")]
    pub issue_prefix: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            issue_prefix: default_prefix(),
        }
    }
}

fn default_prefix() -> String {
    DEFAULT_PREFIX.to_string()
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
    Ok(config)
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

/// Load the config from the default path, defaulting to the `I` prefix when
/// the file is missing.
pub fn load_config() -> Result<Config, ConfigError> {
    load_config_from(CONFIG_PATH)
}

fn load_config_from(path: impl AsRef<Path>) -> Result<Config, ConfigError> {
    let path = path.as_ref();
    match fs::read_to_string(path) {
        Ok(content) => parse_config_at(path, &content),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Config::default()),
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
}
