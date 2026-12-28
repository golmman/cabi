use std::error::Error;
use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Status of a backlog item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Item is queued and not yet started.
    Todo,
    /// Item is currently being worked on.
    Doing,
    /// Item is paused and cannot be the next item (priority 0).
    Blocked,
    /// Item is finished and stored in the archive.
    Done,
}

impl Status {
    /// Canonical lowercase name of the status.
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Doing => "doing",
            Status::Blocked => "blocked",
            Status::Done => "done",
        }
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error returned when a string is not a valid item status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusParseError {
    value: String,
}

impl fmt::Display for StatusParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid status {:?}: expected todo, doing, blocked or done",
            self.value
        )
    }
}

impl Error for StatusParseError {}

impl FromStr for Status {
    type Err = StatusParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "todo" => Ok(Status::Todo),
            "doing" => Ok(Status::Doing),
            "blocked" => Ok(Status::Blocked),
            "done" => Ok(Status::Done),
            other => Err(StatusParseError {
                value: other.to_string(),
            }),
        }
    }
}

/// A backlog item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Item {
    /// Unique item identifier, configured prefix (default `I`) followed by an integer (`I0`, `I1`, ...).
    pub id: String,
    /// Priority where lower is more important; `0` is the next item.
    pub priority: i64,
    /// Short item title, at most 60 characters.
    pub title: String,
    /// Current item status.
    pub status: Status,
    /// Tags classifying the item (defaults to an empty list).
    #[serde(default)]
    pub tags: Vec<String>,
}

impl Item {
    /// Serialize the item as a compact single-line JSON object (no newline).
    pub fn to_json_line(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parse an item from a single JSON line, rejecting trailing content.
    pub fn from_json_line(line: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(line)
    }
}
