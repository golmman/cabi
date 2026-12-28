use std::error::Error;
use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::config::{DEFAULT_ARCHIVE_PATH, DEFAULT_BACKLOG_PATH, ProjectPaths};
use crate::model::Item;

/// Default path of the open backlog file, relative to the current directory.
pub const BACKLOG_PATH: &str = DEFAULT_BACKLOG_PATH;
/// Default path of the archive file, relative to the current directory.
pub const ARCHIVE_PATH: &str = DEFAULT_ARCHIVE_PATH;

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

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
    Serialization {
        path: PathBuf,
        message: String,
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
            StorageError::Serialization { path, message } => {
                write!(f, "{}: failed to serialize item: {message}", path.display())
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

/// Write items as JSONL using a temporary file in the same directory and a
/// rename over the target. Items are written in the given order.
pub fn write_items_atomic(path: impl AsRef<Path>, items: &[Item]) -> Result<(), StorageError> {
    let path = path.as_ref();
    let parent = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    fs::create_dir_all(parent).map_err(|source| StorageError::Io {
        path: parent.to_path_buf(),
        source,
    })?;

    let mut content = String::new();
    for item in items {
        let line = item
            .to_json_line()
            .map_err(|error| StorageError::Serialization {
                path: path.to_path_buf(),
                message: error.to_string(),
            })?;
        content.push_str(&line);
        content.push('\n');
    }

    let base_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("cabi");
    let temp_path = write_temp_file(parent, base_name, content.as_bytes())?;

    if let Err(source) = fs::rename(&temp_path, path) {
        let _ = fs::remove_file(&temp_path);
        return Err(StorageError::Io {
            path: path.to_path_buf(),
            source,
        });
    }
    Ok(())
}

fn write_temp_file(
    directory: &Path,
    base_name: &str,
    content: &[u8],
) -> Result<PathBuf, StorageError> {
    loop {
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let name = format!(".{base_name}.{}.{counter}.tmp", std::process::id());
        let candidate = directory.join(name);
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(mut file) => {
                let result = (|| -> io::Result<()> {
                    file.write_all(content)?;
                    file.flush()?;
                    file.sync_all()?;
                    Ok(())
                })();
                drop(file);
                if let Err(source) = result {
                    let _ = fs::remove_file(&candidate);
                    return Err(StorageError::Io {
                        path: candidate,
                        source,
                    });
                }
                return Ok(candidate);
            }
            Err(source) if source.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(source) => {
                return Err(StorageError::Io {
                    path: candidate,
                    source,
                });
            }
        }
    }
}

/// Create missing backlog and archive files as empty files using the default
/// paths.
pub fn init_backlog_files() -> Result<(Vec<PathBuf>, Vec<PathBuf>), StorageError> {
    init_backlog_files_at(&ProjectPaths::default())
}

/// Create missing backlog and archive files at the configured paths.
///
/// Existing files are skipped and never read or modified. Parent directories
/// are created as needed. Returns the paths that were created and the paths
/// that already existed, both in fixed order (backlog, archive).
pub fn init_backlog_files_at(
    paths: &ProjectPaths,
) -> Result<(Vec<PathBuf>, Vec<PathBuf>), StorageError> {
    let mut created = Vec::new();
    let mut skipped = Vec::new();
    for path in [&paths.backlog, &paths.archive] {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|source| StorageError::Io {
                path: parent.to_path_buf(),
                source,
            })?;
        }
        match OpenOptions::new().write(true).create_new(true).open(path) {
            Ok(_) => created.push(path.to_path_buf()),
            Err(source) if source.kind() == io::ErrorKind::AlreadyExists => {
                skipped.push(path.to_path_buf());
            }
            Err(source) => {
                return Err(StorageError::Io {
                    path: path.to_path_buf(),
                    source,
                });
            }
        }
    }
    Ok((created, skipped))
}

/// Write the backlog sorted by ascending priority, with proposed items
/// (null priority) placed after all prioritized items while preserving the
/// relative order within each group.
pub fn write_backlog(items: &[Item]) -> Result<(), StorageError> {
    write_backlog_at(ProjectPaths::default().backlog, items)
}

/// Write the backlog to an explicit path sorted by ascending priority, with
/// proposed items (null priority) placed after all prioritized items while
/// preserving the relative order within each group.
pub fn write_backlog_at(path: impl AsRef<Path>, items: &[Item]) -> Result<(), StorageError> {
    let mut sorted = items.to_vec();
    sorted.sort_by_key(|item| (item.priority.is_none(), item.priority.unwrap_or(0)));
    write_items_atomic(path, &sorted)
}

/// Write the archive preserving the given order.
pub fn write_archive(items: &[Item]) -> Result<(), StorageError> {
    write_archive_at(ProjectPaths::default().archive, items)
}

/// Write the archive to an explicit path preserving the given order.
pub fn write_archive_at(path: impl AsRef<Path>, items: &[Item]) -> Result<(), StorageError> {
    write_items_atomic(path, items)
}
