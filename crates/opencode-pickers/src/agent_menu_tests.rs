use std::collections::HashMap;

use super::{AgentMenu, Extra, LOG_CAP, counts, items, log_add};

fn primaries() -> Vec<(String, String)> {
    ["plan", "docs", "build"].map(|n| (n.to_owned(), n.to_owned())).to_vec()
}

fn extra(key: &str, label: &str) -> Extra {
    Extra { key: key.into(), label: label.into(), note: String::new() }
}

fn keys(used: &HashMap<String, u32>, query: &str) -> Vec<String> {
    let extras = vec![extra("skill:review", "Révision"), extra("agent:explore", "explore")];
    items(primaries(), AgentMenu { extras, used: used.clone() }, query).into_iter().map(|i| i.key).collect()
}

#[test]
fn build_and_plan_lead_then_use_then_name() {
    assert_eq!(keys(&HashMap::new(), ""), ["build", "plan", "docs", "agent:explore", "skill:review"]);
    let used = counts(&["skill:review", "skill:review", "agent:explore"].map(String::from));
    assert_eq!(keys(&used, ""), ["build", "plan", "skill:review", "agent:explore", "docs"]);
}

#[test]
fn the_query_ignores_case_and_accents() {
    assert_eq!(keys(&HashMap::new(), "REVIS"), ["skill:review"]);
    assert!(keys(&HashMap::new(), "zzz").is_empty());
}

#[test]
fn the_log_keeps_its_latest_entries() {
    let log = log_add(vec!["old".into(); LOG_CAP], ["new".to_owned()]);
    assert_eq!(log.len(), LOG_CAP);
    assert_eq!(log.last().map(String::as_str), Some("new"));
    assert_eq!(counts(&log)["old"], LOG_CAP as u32 - 1);
}
