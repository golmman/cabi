use std::str::FromStr;

use cabi::model::{Item, Status};

#[test]
fn item_json_roundtrip() {
    let item = Item {
        id: "I3".to_string(),
        priority: 2,
        title: "Example item".to_string(),
        status: Status::Doing,
        tags: vec!["cli".to_string(), "core".to_string()],
    };
    let line = item.to_json_line().expect("serialize item");
    assert_eq!(Item::from_json_line(&line).expect("parse item"), item);
}

#[test]
fn omitted_tags_default_to_empty() {
    let item =
        Item::from_json_line(r#"{"id":"I0","priority":0,"title":"No tags","status":"todo"}"#)
            .expect("parse item without tags");
    assert!(item.tags.is_empty());
    assert_eq!(item.status, Status::Todo);
}

#[test]
fn serialized_json_always_includes_tags_and_canonical_field_order() {
    let item = Item {
        id: "I0".to_string(),
        priority: 0,
        title: "Canonical".to_string(),
        status: Status::Blocked,
        tags: Vec::new(),
    };
    let line = item.to_json_line().expect("serialize item");
    assert_eq!(
        line,
        r#"{"id":"I0","priority":0,"title":"Canonical","status":"blocked","tags":[]}"#
    );
    assert!(line.contains(r#""tags":[]"#));
}

#[test]
fn unknown_fields_are_rejected() {
    let result = Item::from_json_line(
        r#"{"id":"I0","priority":0,"title":"Extra","status":"todo","tags":[],"owner":"x"}"#,
    );
    assert!(result.is_err());
}

#[test]
fn invalid_status_fails_deserialization() {
    let result = Item::from_json_line(r#"{"id":"I0","priority":0,"title":"Bad","status":"later"}"#);
    assert!(result.is_err());
}

#[test]
fn status_display_and_parse_roundtrip() {
    for status in [Status::Todo, Status::Doing, Status::Blocked, Status::Done] {
        let text = status.to_string();
        let parsed = Status::from_str(&text).expect("parse status");
        assert_eq!(parsed, status);
        assert_eq!(
            serde_json::to_string(&status).expect("serialize status"),
            format!("\"{text}\"")
        );
    }
    assert!("pending".parse::<Status>().is_err());
    assert!("Todo".parse::<Status>().is_err());
}
