use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::{Item, Status};
use crate::storage::{ARCHIVE_PATH, BACKLOG_PATH};

/// A validation problem found in a backlog or archive file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    pub path: PathBuf,
    pub line: Option<usize>,
    pub message: String,
}

impl ValidationError {
    fn new(path: &Path, line: Option<usize>, message: impl Into<String>) -> Self {
        Self {
            path: path.to_path_buf(),
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(f, "{}:{}: {}", self.path.display(), line, self.message),
            None => write!(f, "{}: {}", self.path.display(), self.message),
        }
    }
}

impl std::error::Error for ValidationError {}

/// Validate the default backlog and archive files.
pub fn validate_default() -> Vec<ValidationError> {
    validate_files(BACKLOG_PATH, ARCHIVE_PATH)
}

/// Validate a backlog file and an archive file, collecting all errors.
pub fn validate_files(
    backlog_path: impl AsRef<Path>,
    archive_path: impl AsRef<Path>,
) -> Vec<ValidationError> {
    let backlog_path = backlog_path.as_ref();
    let archive_path = archive_path.as_ref();

    let mut errors = Vec::new();
    let backlog = parse_file(backlog_path, &mut errors);
    let archive = parse_file(archive_path, &mut errors);

    let mut seen_ids: HashSet<&str> = HashSet::new();
    let mut seen_priorities: HashSet<i64> = HashSet::new();
    let mut has_zero_priority = false;
    let mut previous_priority: Option<i64> = None;

    for (line, item) in &backlog {
        validate_item_common(backlog_path, *line, item, &mut errors);

        if !seen_ids.insert(item.id.as_str()) {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!("duplicate id {:?}", item.id),
            ));
        }

        if item.priority < 0 {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!("priority must be non-negative, got {}", item.priority),
            ));
        }

        if item.status == Status::Done {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                "done items are not allowed in the backlog",
            ));
        }

        if item.status == Status::Blocked && item.priority == 0 {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                "blocked items cannot have priority 0",
            ));
        }

        if !seen_priorities.insert(item.priority) {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!("duplicate priority {}", item.priority),
            ));
        }

        if item.priority == 0 {
            has_zero_priority = true;
        }

        if let Some(previous) = previous_priority
            && item.priority < previous
        {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!(
                    "backlog is not sorted by priority ascending: priority {} follows {}",
                    item.priority, previous
                ),
            ));
        }
        previous_priority = Some(item.priority);
    }

    if !backlog.is_empty() && !has_zero_priority {
        errors.push(ValidationError::new(
            backlog_path,
            None,
            "backlog must contain an item with priority 0",
        ));
    }

    for (line, item) in &archive {
        validate_item_common(archive_path, *line, item, &mut errors);

        if !seen_ids.insert(item.id.as_str()) {
            errors.push(ValidationError::new(
                archive_path,
                Some(*line),
                format!("duplicate id {:?}", item.id),
            ));
        }

        if item.priority < 0 {
            errors.push(ValidationError::new(
                archive_path,
                Some(*line),
                format!("priority must be non-negative, got {}", item.priority),
            ));
        }

        if item.status != Status::Done {
            errors.push(ValidationError::new(
                archive_path,
                Some(*line),
                format!(
                    "only done items are allowed in the archive, got {}",
                    item.status
                ),
            ));
        }

        if item.status == Status::Blocked && item.priority == 0 {
            errors.push(ValidationError::new(
                archive_path,
                Some(*line),
                "blocked items cannot have priority 0",
            ));
        }
    }

    errors
}

fn parse_file(path: &Path, errors: &mut Vec<ValidationError>) -> Vec<(usize, Item)> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            errors.push(ValidationError::new(path, None, "missing file"));
            return Vec::new();
        }
        Err(error) => {
            errors.push(ValidationError::new(
                path,
                None,
                format!("I/O error: {error}"),
            ));
            return Vec::new();
        }
    };

    let mut items = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let line_number = index + 1;
        if line.trim().is_empty() {
            errors.push(ValidationError::new(
                path,
                Some(line_number),
                "blank line not allowed",
            ));
            continue;
        }
        match Item::from_json_line(line) {
            Ok(item) => items.push((line_number, item)),
            Err(error) => errors.push(ValidationError::new(
                path,
                Some(line_number),
                format!("invalid JSON: {error}"),
            )),
        }
    }
    items
}

fn validate_item_common(path: &Path, line: usize, item: &Item, errors: &mut Vec<ValidationError>) {
    if !is_valid_id(&item.id) {
        errors.push(ValidationError::new(
            path,
            Some(line),
            format!(
                "invalid id {:?}: expected I<digits> without leading zeros",
                item.id
            ),
        ));
    }

    let title_len = item.title.chars().count();
    if title_len > 60 {
        errors.push(ValidationError::new(
            path,
            Some(line),
            format!("title exceeds 60 characters (got {title_len})"),
        ));
    }
}

fn is_valid_id(id: &str) -> bool {
    let Some(digits) = id.strip_prefix('I') else {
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
