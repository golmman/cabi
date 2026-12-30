use std::error::Error;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::config::{DEFAULT_ARCHIVE_PATH, DEFAULT_BACKLOG_PATH, ProjectPaths};
use crate::model::Item;

/// Default path of the open backlog file, relative to the current directory.
pub const BACKLOG_PATH: &str = DEFAULT_BACKLOG_PATH;
/// Default path of the archive file, relative to the current directory.
pub const ARCHIVE_PATH: &str = DEFAULT_ARCHIVE_PATH;

/// Errors returned by backlog storage operations.
#[derive(Debug)]
pub enum StorageError {
    MissingFile(PathBuf),
    Io {
        path: PathBuf,
        source: io::Error,
    },
    MalformedJson {
        path: PathBuf,
        line: usize,
        message: String,
    },
    BlankLine {
        path: PathBuf,
        line: usize,
    },
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::MissingFile(path) => {
                write!(f, "missing file: {}", path.display())
            }
            StorageError::Io { path, source } => {
                write!(f, "{}: I/O error: {source}", path.display())
            }
            StorageError::MalformedJson {
                path,
                line,
                message,
            } => write!(f, "{}:{}: invalid JSON: {message}", path.display(), line),
            StorageError::BlankLine { path, line } => {
                write!(f, "{}:{}: blank line not allowed", path.display(), line)
            }
        }
    }
}

impl Error for StorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            StorageError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Read all items from a JSONL file, preserving file order.
pub fn read_items(path: impl AsRef<Path>) -> Result<Vec<Item>, StorageError> {
    let path = path.as_ref();
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(source) if source.kind() == io::ErrorKind::NotFound => {
            return Err(StorageError::MissingFile(path.to_path_buf()));
        }
        Err(source) => {
            return Err(StorageError::Io {
                path: path.to_path_buf(),
                source,
            });
        }
    };

    let mut items = Vec::new();
    for (index, line) in content.lines().enumerate() {
        let line_number = index + 1;
        if line.trim().is_empty() {
            return Err(StorageError::BlankLine {
                path: path.to_path_buf(),
                line: line_number,
            });
        }
        let item = Item::from_json_line(line).map_err(|error| StorageError::MalformedJson {
            path: path.to_path_buf(),
            line: line_number,
            message: error.to_string(),
        })?;
        items.push(item);
    }
    Ok(items)
}

/// Read all items from the default backlog file.
pub fn read_backlog() -> Result<Vec<Item>, StorageError> {
    read_items(ProjectPaths::default().backlog)
}

/// Read all items from the default archive file.
pub fn read_archive() -> Result<Vec<Item>, StorageError> {
    read_items(ProjectPaths::default().archive)
}
