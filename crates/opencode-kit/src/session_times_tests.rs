#![allow(clippy::unwrap_used, clippy::expect_used)]

use super::*;

fn rows(json: &str) -> History {
    let page: Page = serde_json::from_str(json).unwrap();
    let mut history = Fold::default();
    page.data.iter().for_each(|row| history.push(row));
    history.out
}

#[test]
fn only_completed_compactions_are_kept() {
    let history = rows(
        r#"{"data":[
            {"type":"user","id":"msg_1","time":{"created":10}},
            {"type":"compaction","id":"msg_2","status":"completed","time":{"created":20}},
            {"type":"compaction","id":"msg_3","status":"failed","time":{"created":30}},
            {"type":"compaction","id":"msg_4","status":"running","time":{"created":40}},
            {"type":"assistant","id":"msg_5","time":{"created":41,"completed":50}}
        ]}"#,
    );
    assert_eq!(history.compactions, [Compacted { id: "msg_2".into(), at: 20 }]);
    assert_eq!(history.turns, [TurnTime { sent: 10, done: 50 }]);
}
