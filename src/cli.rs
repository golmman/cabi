use clap::{Parser, Subcommand};
use serde::Serialize;

use std::path::{Path, PathBuf};

use cabi::config::{
    CONFIG_PATH, Config, ProjectPaths, id_format_error, load_config_from, validate_id,
};
use cabi::model::{Item, Status};
use cabi::schema::item_schema;
use cabi::storage::{init_backlog_files_at, read_items, write_archive_at, write_backlog_at};
use cabi::validate::validate_configured;

/// Minimalistic backlog item system for human/AI collaboration.
///
/// Output is human-readable by default; pass `--json` for JSON output.
#[derive(Debug, Parser)]
#[command(name = "cabi", version, about)]
pub struct Cli {
    /// Use JSON output instead of human-readable output.
    #[arg(long, global = true)]
    pub json: bool,

    /// Path to the optional project config file.
    #[arg(long, global = true, default_value = CONFIG_PATH)]
    pub config: PathBuf,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Create empty backlog and archive files without overwriting existing ones.
    Init,
    /// Validate backlog and archive files.
    Validate,
    /// Show the next item to implement.
    Next,
    /// Show an item from the backlog or archive.
    Read {
        /// Item id, e.g. I0.
        id: String,
    },
    /// List all items in the backlog.
    List,
    /// Change an item status; `done` moves it to the archive.
    Transition {
        /// Item id, e.g. I0.
        id: String,
        /// New status: todo, doing, blocked, proposed or done.
        status: String,
    },
    /// Print the JSON schema for backlog items.
    Schema,
}

impl Cli {
    pub fn run(self) -> Result<u8, String> {
        let human = !self.json;
        let config_path = &self.config;
        match self.command {
            Command::Init => run_init(human, config_path),
            Command::Validate => {
                let errors = validate_configured(config_path);
                if human {
                    if errors.is_empty() {
                        println!("valid");
                    } else {
                        for error in &errors {
                            println!("{error}");
                        }
                    }
                } else {
                    let output = ValidateOutput {
                        valid: errors.is_empty(),
                        errors: (!errors.is_empty())
                            .then(|| errors.iter().map(ToString::to_string).collect()),
                    };
                    let json = serde_json::to_string(&output)
                        .map_err(|error| format!("validate: {error}"))?;
                    println!("{json}");
                }
                Ok(if errors.is_empty() { 0 } else { 1 })
            }
            Command::Next => run_next(human, config_path),
            Command::Read { id } => run_read(&id, human, config_path),
            Command::List => run_list(human, config_path),
            Command::Transition { id, status } => run_transition(&id, &status, human, config_path),
            Command::Schema => run_schema(human),
        }
    }
}

#[derive(Serialize)]
struct InitOutput {
    created: Vec<String>,
    skipped: Vec<String>,
}

#[derive(Serialize)]
struct ValidateOutput {
    valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<Vec<String>>,
}

#[derive(Serialize)]
struct ErrorOutput {
    error: String,
}

fn command_error(human: bool, message: &str) -> String {
    if human {
        message.to_string()
    } else {
        serde_json::to_string(&ErrorOutput {
            error: message.to_string(),
        })
        .unwrap_or_else(|_| format!("{{\"error\":\"{}\"}}", message.replace('"', "\\\"")))
    }
}

fn format_item_human(item: &Item) -> String {
    let tags = if item.tags.is_empty() {
        "-".to_string()
    } else {
        item.tags.join(", ")
    };
    format!(
        "id: {}\npriority: {}\ntitle: {}\nstatus: {}\ntags: {}",
        item.id,
        item.priority
            .map_or_else(|| "null".to_string(), |priority| priority.to_string()),
        item.title,
        item.status,
        tags
    )
}

fn escape_table_cell(value: &str) -> String {
    value.replace('|', "\\|").replace(['\r', '\n'], " ")
}

fn format_list_table(items: &[Item]) -> String {
    let headers = ["id", "priority", "title", "status"];
    let rows: Vec<[String; 4]> = items
        .iter()
        .map(|item| {
            [
                escape_table_cell(&item.id),
                item.priority
                    .map_or_else(|| "null".to_string(), |priority| priority.to_string()),
                escape_table_cell(&item.title),
                item.status.to_string(),
            ]
        })
        .collect();

    let mut widths = headers.map(|header| header.chars().count().max(3));
    for row in &rows {
        for (width, cell) in widths.iter_mut().zip(row) {
            *width = (*width).max(cell.chars().count());
        }
    }

    let format_row = |cells: [&str; 4]| {
        let mut line = String::from("|");
        for (index, cell) in cells.iter().enumerate() {
            let width = widths[index];
            line.push(' ');
            line.push_str(cell);
            line.push_str(&" ".repeat(width - cell.chars().count()));
            line.push_str(" |");
        }
        line
    };

    let header_line = format_row(headers);
    let separator = {
        let mut line = String::from("|");
        for width in widths {
            line.push(' ');
            line.push_str(&"-".repeat(width));
            line.push_str(" |");
        }
        line
    };
    let mut lines = vec![header_line, separator];
    for row in &rows {
        lines.push(format_row([
            row[0].as_str(),
            row[1].as_str(),
            row[2].as_str(),
            row[3].as_str(),
        ]));
    }
    lines.join("\n")
}

fn run_init(human: bool, config_path: &Path) -> Result<u8, String> {
    let config = config_or_error(human, config_path)?;
    let paths = ProjectPaths::from_config(&config);
    let (created, skipped) =
        init_backlog_files_at(&paths).map_err(|error| command_error(human, &error.to_string()))?;
    let created: Vec<String> = created
        .into_iter()
        .map(|path| path.display().to_string())
        .collect();
    let skipped: Vec<String> = skipped
        .into_iter()
        .map(|path| path.display().to_string())
        .collect();
    if human {
        if created.is_empty() {
            return Ok(0);
        }
        for path in &created {
            println!("created {path}");
        }
        for path in &skipped {
            println!("skipped {path}");
        }
    } else {
        let json = serde_json::to_string(&InitOutput { created, skipped })
            .map_err(|error| command_error(human, &error.to_string()))?;
        println!("{json}");
    }
    Ok(0)
}

fn config_or_error(human: bool, config_path: &Path) -> Result<Config, String> {
    load_config_from(config_path).map_err(|error| command_error(human, &error.to_string()))
}

fn check_requested_id(id: &str, prefix: &str, human: bool) -> Result<(), String> {
    if validate_id(id, prefix) {
        Ok(())
    } else {
        Err(command_error(
            human,
            &format!("invalid id {id:?}: {}", id_format_error(prefix)),
        ))
    }
}

fn run_list(human: bool, config_path: &Path) -> Result<u8, String> {
    let config = config_or_error(human, config_path)?;
    let paths = ProjectPaths::from_config(&config);
    let items =
        read_items(&paths.backlog).map_err(|error| command_error(human, &error.to_string()))?;
    if human {
        if !items.is_empty() {
            println!("{}", format_list_table(&items));
        }
    } else {
        let json = serde_json::to_string(&items)
            .map_err(|error| command_error(human, &error.to_string()))?;
        println!("{json}");
    }
    Ok(0)
}

fn run_read(id: &str, human: bool, config_path: &Path) -> Result<u8, String> {
    let config = config_or_error(human, config_path)?;
    let paths = ProjectPaths::from_config(&config);
    check_requested_id(id, &config.issue_prefix, human)?;
    let backlog =
        read_items(&paths.backlog).map_err(|error| command_error(human, &error.to_string()))?;
    let archive =
        read_items(&paths.archive).map_err(|error| command_error(human, &error.to_string()))?;
    let item = backlog
        .into_iter()
        .chain(archive)
        .find(|item| item.id == id)
        .ok_or_else(|| command_error(human, &format!("unknown item id: {id}")))?;
    print_item(&item, human)
}

fn run_next(human: bool, config_path: &Path) -> Result<u8, String> {
    let config = config_or_error(human, config_path)?;
    let paths = ProjectPaths::from_config(&config);
    let items =
        read_items(&paths.backlog).map_err(|error| command_error(human, &error.to_string()))?;
    let item = items
        .into_iter()
        .find(|item| item.priority == Some(0) && item.status != Status::Proposed)
        .ok_or_else(|| command_error(human, "no item with priority 0 in backlog"))?;
    if item.status == Status::Blocked {
        return Err(command_error(human, "blocked item cannot have priority 0"));
    }
    print_item(&item, human)
}

fn run_transition(id: &str, status: &str, human: bool, config_path: &Path) -> Result<u8, String> {
    let new_status = status
        .parse::<Status>()
        .map_err(|error| command_error(human, &error.to_string()))?;

    let config = config_or_error(human, config_path)?;
    let paths = ProjectPaths::from_config(&config);
    check_requested_id(id, &config.issue_prefix, human)?;
    let mut backlog =
        read_items(&paths.backlog).map_err(|error| command_error(human, &error.to_string()))?;
    let mut archive =
        read_items(&paths.archive).map_err(|error| command_error(human, &error.to_string()))?;

    let found = backlog
        .iter()
        .find(|item| item.id == id)
        .or_else(|| archive.iter().find(|item| item.id == id))
        .cloned()
        .ok_or_else(|| command_error(human, &format!("unknown item id: {id}")))?;

    if found.status == new_status {
        return print_item(&found, human);
    }

    let mut updated = found;
    if new_status == Status::Proposed {
        updated.priority = None;
    } else if updated.status == Status::Proposed {
        let next_priority = backlog
            .iter()
            .filter_map(|item| item.priority)
            .max()
            .map_or(0, |max| max + 1);
        updated.priority = Some(next_priority);
    }
    updated.status = new_status;

    if new_status == Status::Done {
        let backlog_changed = if let Some(position) = backlog.iter().position(|item| item.id == id)
        {
            backlog.remove(position);
            true
        } else {
            false
        };
        if let Some(position) = archive.iter().position(|item| item.id == id) {
            archive.remove(position);
        }
        archive.push(updated.clone());
        if backlog_changed {
            write_backlog_at(&paths.backlog, &backlog)
                .map_err(|error| command_error(human, &error.to_string()))?;
        }
        write_archive_at(&paths.archive, &archive)
            .map_err(|error| command_error(human, &error.to_string()))?;
    } else {
        let archive_changed = if let Some(position) = archive.iter().position(|item| item.id == id)
        {
            archive.remove(position);
            true
        } else {
            false
        };
        if let Some(position) = backlog.iter().position(|item| item.id == id) {
            backlog[position] = updated.clone();
        } else {
            backlog.push(updated.clone());
        }
        write_backlog_at(&paths.backlog, &backlog)
            .map_err(|error| command_error(human, &error.to_string()))?;
        if archive_changed {
            write_archive_at(&paths.archive, &archive)
                .map_err(|error| command_error(human, &error.to_string()))?;
        }
    }

    print_item(&updated, human)
}

fn run_schema(human: bool) -> Result<u8, String> {
    let schema = item_schema().map_err(|error| command_error(human, &error.to_string()))?;
    let json = if human {
        serde_json::to_string_pretty(&schema)
    } else {
        serde_json::to_string(&schema)
    }
    .map_err(|error| command_error(human, &error.to_string()))?;
    println!("{json}");
    Ok(0)
}

fn print_item(item: &Item, human: bool) -> Result<u8, String> {
    if human {
        println!("{}", format_item_human(item));
    } else {
        let json = serde_json::to_string(item)
            .map_err(|error| command_error(human, &error.to_string()))?;
        println!("{json}");
    }
    Ok(0)
}
