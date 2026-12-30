use std::collections::HashSet;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::{
    CONFIG_PATH, DEFAULT_PREFIX, ProjectPaths, id_format_error, load_config_from, validate_id,
};
use crate::model::{Item, Status};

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

/// Validate the default backlog and archive files using the configured id
/// prefix.
pub fn validate_default() -> Vec<ValidationError> {
    validate_configured(CONFIG_PATH)
}

/// Validate the backlog and archive files resolved from the config at
/// `config_path`.
pub fn validate_configured(config_path: impl AsRef<Path>) -> Vec<ValidationError> {
    let config_path = config_path.as_ref();
    let mut errors = Vec::new();
    let (paths, prefix, plans) = match load_config_from(config_path) {
        Ok(config) => {
            let paths = ProjectPaths::from_config(&config);
            (paths, Some(config.issue_prefix), Some(config.plans_path))
        }
        Err(error) => {
            errors.push(ValidationError::new(
                error.path(),
                None,
                error.message().to_string(),
            ));
            (ProjectPaths::default(), None, None)
        }
    };
    errors.extend(validate_files_inner(
        &paths.backlog,
        &paths.archive,
        prefix.as_deref(),
        plans.as_deref(),
    ));
    errors
}

/// Validate a backlog file and an archive file using the default `I` prefix,
/// collecting all errors.
pub fn validate_files(
    backlog_path: impl AsRef<Path>,
    archive_path: impl AsRef<Path>,
) -> Vec<ValidationError> {
    validate_files_with_prefix(backlog_path, archive_path, DEFAULT_PREFIX)
}

/// Validate a backlog file and an archive file against an explicit id prefix.
pub fn validate_files_with_prefix(
    backlog_path: impl AsRef<Path>,
    archive_path: impl AsRef<Path>,
    prefix: &str,
) -> Vec<ValidationError> {
    validate_files_inner(
        backlog_path.as_ref(),
        archive_path.as_ref(),
        Some(prefix),
        None,
    )
}

fn validate_files_inner(
    backlog_path: &Path,
    archive_path: &Path,
    prefix: Option<&str>,
    plans_path: Option<&str>,
) -> Vec<ValidationError> {
    let mut errors = Vec::new();
    let backlog = parse_file(backlog_path, &mut errors);
    let archive = parse_file(archive_path, &mut errors);

    let mut seen_ids: HashSet<&str> = HashSet::new();
    let mut seen_priorities: HashSet<i64> = HashSet::new();
    let mut has_zero_priority = false;
    let mut has_prioritized_item = false;
    let mut prioritized_count: usize = 0;
    let mut seen_proposed = false;
    let mut previous_priority: Option<i64> = None;

    for (line, item) in &backlog {
        validate_item_common(backlog_path, *line, item, prefix, &mut errors);
        if let Some(plans_path) = plans_path {
            validate_item_details(backlog_path, *line, item, plans_path, &mut errors);
        }

        if !seen_ids.insert(item.id.as_str()) {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!("duplicate id {:?}", item.id),
            ));
        }

        if item.status == Status::Done {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                "done items are not allowed in the backlog",
            ));
        }

        if item.status == Status::Proposed {
            seen_proposed = true;
            continue;
        }

        let Some(priority) = item.priority else {
            continue;
        };
        has_prioritized_item = true;

        if seen_proposed {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                "backlog is not sorted by priority ascending: proposed item precedes prioritized item",
            ));
        }

        if item.status == Status::Blocked && priority == 0 {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                "blocked items cannot have priority 0",
            ));
        }

        if !seen_priorities.insert(priority) {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!("duplicate priority {priority}"),
            ));
        }

        if priority == 0 {
            has_zero_priority = true;
        }
        if priority >= 0 {
            prioritized_count += 1;
        }

        if let Some(previous) = previous_priority
            && priority < previous
        {
            errors.push(ValidationError::new(
                backlog_path,
                Some(*line),
                format!(
                    "backlog is not sorted by priority ascending: priority {priority} follows {previous}"
                ),
            ));
        }
        previous_priority = Some(priority);
    }

    if has_prioritized_item && !has_zero_priority {
        errors.push(ValidationError::new(
            backlog_path,
            None,
            "backlog must contain an item with priority 0",
        ));
    }

    if prioritized_count > 0 {
        let missing: Vec<String> = (0..prioritized_count)
            .filter(|priority| !seen_priorities.contains(&(*priority as i64)))
            .map(|priority| priority.to_string())
            .collect();
        let mut unexpected: Vec<i64> = seen_priorities
            .iter()
            .copied()
            .filter(|priority| *priority >= prioritized_count as i64)
            .collect();
        unexpected.sort_unstable();
        if !missing.is_empty() || !unexpected.is_empty() {
            let mut details = Vec::new();
            if !missing.is_empty() {
                details.push(format!("missing {}", missing.join(", ")));
            }
            if !unexpected.is_empty() {
                let values: Vec<String> = unexpected.iter().map(ToString::to_string).collect();
                details.push(format!("unexpected {}", values.join(", ")));
            }
            errors.push(ValidationError::new(
                backlog_path,
                None,
                format!(
                    "backlog priorities must be contiguous from 0 through {}: {}",
                    prioritized_count - 1,
                    details.join("; ")
                ),
            ));
        }
    }

    for (line, item) in &archive {
        validate_item_common(archive_path, *line, item, prefix, &mut errors);
        if let Some(plans_path) = plans_path {
            validate_item_details(archive_path, *line, item, plans_path, &mut errors);
        }

        if !seen_ids.insert(item.id.as_str()) {
            errors.push(ValidationError::new(
                archive_path,
                Some(*line),
                format!("duplicate id {:?}", item.id),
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
    }

    errors
}

fn parse_file(path: &Path, errors: &mut Vec<ValidationError>) -> Vec<(usize, Item)> {
    match fs::metadata(path) {
        Ok(metadata) if !metadata.is_file() => {
            errors.push(ValidationError::new(path, None, "not a regular file"));
            return Vec::new();
        }
        Ok(_) => {}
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
    }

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

fn validate_item_details(
    item_path: &Path,
    line: usize,
    item: &Item,
    plans_path: &str,
    errors: &mut Vec<ValidationError>,
) {
    let details_path = PathBuf::from(plans_path.replace("<itemid>", &item.id)).join("details.md");
    match fs::metadata(&details_path) {
        Ok(metadata) if metadata.is_file() => match fs::read_to_string(&details_path) {
            Ok(content) if !content.trim().is_empty() => {}
            Ok(_) => errors.push(ValidationError::new(
                item_path,
                Some(line),
                format!(
                    "item {}: details file {} is blank",
                    item.id,
                    details_path.display()
                ),
            )),
            Err(error) => errors.push(ValidationError::new(
                item_path,
                Some(line),
                format!(
                    "item {}: cannot read details file {}: {error}",
                    item.id,
                    details_path.display()
                ),
            )),
        },
        Ok(_) => errors.push(ValidationError::new(
            item_path,
            Some(line),
            format!(
                "item {}: details path {} is not a regular file",
                item.id,
                details_path.display()
            ),
        )),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            errors.push(ValidationError::new(
                item_path,
                Some(line),
                format!(
                    "item {}: missing details file {}",
                    item.id,
                    details_path.display()
                ),
            ));
        }
        Err(error) => errors.push(ValidationError::new(
            item_path,
            Some(line),
            format!(
                "item {}: cannot access details file {}: {error}",
                item.id,
                details_path.display()
            ),
        )),
    }
}

fn validate_item_common(
    path: &Path,
    line: usize,
    item: &Item,
    prefix: Option<&str>,
    errors: &mut Vec<ValidationError>,
) {
    if let Some(prefix) = prefix
        && !validate_id(&item.id, prefix)
    {
        errors.push(ValidationError::new(
            path,
            Some(line),
            format!("invalid id {:?}: {}", item.id, id_format_error(prefix)),
        ));
    }

    if item.title.trim().is_empty() {
        errors.push(ValidationError::new(
            path,
            Some(line),
            "title must not be blank (empty or whitespace-only)",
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

    match (item.status, item.priority) {
        (Status::Proposed, Some(priority)) => {
            errors.push(ValidationError::new(
                path,
                Some(line),
                format!("proposed items must have priority null, got {priority}"),
            ));
        }
        (Status::Proposed, None) => {}
        (_, None) => {
            errors.push(ValidationError::new(
                path,
                Some(line),
                format!(
                    "{} items must have an integer priority, got null",
                    item.status
                ),
            ));
        }
        (_, Some(priority)) if priority < 0 => {
            errors.push(ValidationError::new(
                path,
                Some(line),
                format!("priority must be non-negative, got {priority}"),
            ));
        }
        (_, Some(_)) => {}
    }
}
