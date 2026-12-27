use schemars::schema_for;
use serde_json::Value;

use crate::model::Item;

/// Build the JSON schema describing a backlog item.
pub fn item_schema() -> Result<Value, serde_json::Error> {
    serde_json::to_value(schema_for!(Item))
}
