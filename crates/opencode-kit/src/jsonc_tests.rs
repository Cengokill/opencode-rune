//! Editing one setting of `opencode.jsonc` (the compaction setting) without losing the rest.

#![allow(clippy::unwrap_used)]

use serde_json::json;

use super::*;

const FILE: &str = r#"{
  // the model the user picked
  "model": "anthropic/claude",
  /* compaction settings */
  "compaction": {
    "auto": true, // keep on
  },
}
"#;

#[test]
fn comments_and_trailing_commas_parse() {
    assert_eq!(parse(FILE).unwrap(), json!({ "model": "anthropic/claude", "compaction": { "auto": true } }));
    assert_eq!(parse("").unwrap(), json!({}));
    assert_eq!(parse("  // nothing\n").unwrap(), json!({}));
    assert!(parse("{ \"a\": }").is_err());
}

#[test]
fn a_string_holding_comment_marks_is_kept() {
    assert_eq!(parse(r#"{ "url": "https://example.com/*x*/" }"#).unwrap(), json!({ "url": "https://example.com/*x*/" }));
}

#[test]
fn setting_a_key_keeps_the_comments() {
    let out = set(FILE, "compaction", "reserved", Some(&json!(20000))).unwrap();
    assert!(out.contains("// the model the user picked"));
    assert!(out.contains("/* compaction settings */"));
    assert!(out.contains("// keep on"));
    assert_eq!(parse(&out).unwrap(), json!({ "model": "anthropic/claude", "compaction": { "auto": true, "reserved": 20000 } }));
}

#[test]
fn changing_and_removing_a_key() {
    let changed = set(FILE, "compaction", "auto", Some(&json!(false))).unwrap();
    assert_eq!(parse(&changed).unwrap()["compaction"]["auto"], json!(false));
    assert!(changed.contains("// the model the user picked"));

    let removed = set(FILE, "compaction", "auto", None).unwrap();
    assert_eq!(parse(&removed).unwrap(), json!({ "model": "anthropic/claude", "compaction": {} }));
}

#[test]
fn a_missing_section_or_file_is_created() {
    let out = set("{\n  \"model\": \"x\"\n}\n", "compaction", "auto", Some(&json!(false))).unwrap();
    assert_eq!(parse(&out).unwrap(), json!({ "model": "x", "compaction": { "auto": false } }));
    let fresh = set("", "compaction", "auto", Some(&json!(true))).unwrap();
    assert_eq!(parse(&fresh).unwrap(), json!({ "compaction": { "auto": true } }));
}

#[test]
fn an_unchanged_value_leaves_the_text_alone() {
    assert_eq!(set(FILE, "compaction", "auto", Some(&json!(true))).unwrap(), FILE);
    assert_eq!(set(FILE, "compaction", "missing", None).unwrap(), FILE);
}

#[test]
fn a_file_that_is_not_an_object_is_refused() {
    assert!(set("[1, 2]", "compaction", "auto", Some(&json!(true))).is_err());
    assert!(set("{ \"compaction\": 3 }", "compaction", "auto", Some(&json!(true))).is_err());
}
