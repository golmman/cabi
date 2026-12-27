use clap::{Parser, Subcommand};
use serde::Serialize;

use cabi::validate::validate_default;

/// Minimalistic backlog item system for human/AI collaboration.
///
/// Output is JSON by default; pass `--human` for human-readable output.
#[derive(Debug, Parser)]
#[command(name = "cabi", version, about)]
pub struct Cli {
    /// Use human-readable output instead of JSON.
    #[arg(long, global = true)]
    pub human: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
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
        /// New status: todo, doing, blocked or done.
        status: String,
    },
    /// Print the JSON schema for backlog items.
    Schema,
}

impl Cli {
    pub fn run(self) -> Result<u8, String> {
        let human = self.human;
        match self.command {
            Command::Validate => {
                let errors = validate_default();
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
            Command::Next => Err(not_implemented("next")),
            Command::Read { id } => Err(not_implemented(&format!("read {id}"))),
            Command::List => Err(not_implemented("list")),
            Command::Transition { id, status } => {
                Err(not_implemented(&format!("transition {id} {status}")))
            }
            Command::Schema => Err(not_implemented("schema")),
        }
    }
}

#[derive(Serialize)]
struct ValidateOutput {
    valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    errors: Option<Vec<String>>,
}

fn not_implemented(command: &str) -> String {
    format!("{command}: not implemented")
}
