use std::error::Error;
use std::fmt;
use std::str::FromStr;

use schemars::JsonSchema;
use serde::de::{self, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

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
    /// Item is a vague idea or stretch goal; proposed items have no priority
    /// (`null`) and stay in the backlog.
    Proposed,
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
            Status::Proposed => "proposed",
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
            "invalid status {:?}: expected todo, doing, blocked, proposed or done",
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
            "proposed" => Ok(Status::Proposed),
            "done" => Ok(Status::Done),
            other => Err(StatusParseError {
                value: other.to_string(),
            }),
        }
    }
}

/// A backlog item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, JsonSchema)]
#[schemars(deny_unknown_fields, extend("required" = ["id", "priority", "title", "status"]))]
pub struct Item {
    /// Unique item identifier, configured prefix (default `I`) followed by an integer (`I0`, `I1`, ...).
    pub id: String,
    /// Priority where lower is more important; `0` is the next item. A
    /// non-negative integer for non-proposed items, or `null` for proposed
    /// items.
    pub priority: Option<i64>,
    /// Short item title, at most 60 characters.
    pub title: String,
    /// Current item status.
    pub status: Status,
    /// Tags classifying the item (defaults to an empty list).
    #[serde(default)]
    pub tags: Vec<String>,
}

struct RequiredPriority(Option<i64>);

impl<'de> Deserialize<'de> for RequiredPriority {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct RequiredPriorityVisitor;

        impl<'de> Visitor<'de> for RequiredPriorityVisitor {
            type Value = RequiredPriority;

            fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("an integer priority or null")
            }

            fn visit_unit<E>(self) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(RequiredPriority(None))
            }

            fn visit_none<E>(self) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(RequiredPriority(None))
            }

            fn visit_some<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
            where
                D: Deserializer<'de>,
            {
                i64::deserialize(deserializer).map(|priority| RequiredPriority(Some(priority)))
            }

            fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                Ok(RequiredPriority(Some(value)))
            }

            fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
            where
                E: de::Error,
            {
                i64::try_from(value)
                    .map(|priority| RequiredPriority(Some(priority)))
                    .map_err(|_| E::custom("priority out of range"))
            }
        }

        deserializer.deserialize_any(RequiredPriorityVisitor)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawItem {
    id: String,
    priority: RequiredPriority,
    title: String,
    status: Status,
    #[serde(default)]
    tags: Vec<String>,
}

impl<'de> Deserialize<'de> for Item {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = RawItem::deserialize(deserializer)?;
        Ok(Self {
            id: raw.id,
            priority: raw.priority.0,
            title: raw.title,
            status: raw.status,
            tags: raw.tags,
        })
    }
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
