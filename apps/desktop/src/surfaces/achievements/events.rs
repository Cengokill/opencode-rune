//! The server's events that count toward achievements. Each is read once, as the server's copy
//! takes it (`App::apply_event_shared`), whatever windows then react to it.

use std::cell::RefCell;
use std::collections::VecDeque;

use opencode_feature_achievements::{Edit, End, Plan, Signal, is_test_command, mentions_not_found, tests_passed};
use opencode_kit::client::PreparedToolEvent;
use opencode_kit::model::{CollapsedCallStatus, Delivery, ExecuteSummary, FileChangeStatus, ModelRef, PreparedToolFinish, PreparedToolPayload};
use serde_json::Value;

use super::report::{Hint, did, ended, hint, picked, signal};
use crate::App;
use crate::todos::{Status, Todo};

/// Calls under way whose end is awaited; the oldest goes first.
const AWAITED: usize = 64;
/// How much of a script's answer is read for its commands' exit codes.
const ANSWER_BYTES: usize = 64 * 1024;

/// What a call counts for once it ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Awaited {
    /// Its result says whether tests passed.
    Tests,
    /// It writes this plan, which the chat shows only if the call succeeds.
    Plan(Plan),
}

thread_local! {
    static CALLS: RefCell<VecDeque<(Box<str>, Awaited)>> = const { RefCell::new(VecDeque::new()) };
}

/// A server event other than a tool's, once applied.
pub fn event(s: &App, ty: &str, data: &Value) {
    if !s.persists() || ty.ends_with(".delta") {
        return;
    }
    let session = data["sessionID"].as_str().unwrap_or("");
    match ty {
        "session.created" => {
            if data["parentID"].as_str().is_none_or(str::is_empty) {
                signal(s, Signal::Created);
            }
        }
        "session.forked" => {
            if let Some(from) = data["parentID"].as_str() {
                signal(s, Signal::Forked { session, from });
            }
        }
        "session.model.selected" => {
            // What the window's own picker did not change: another client, a plugin.
            if !data["previous"].is_null() {
                picked(s, &ModelRef::parse(&data["previous"]), &ModelRef::parse(&data["model"]));
            }
        }
        "session.execution.started" => {
            signal(s, Signal::Started { session, root: s.root_of(session) == session });
            at_work(s, session);
        }
        "session.execution.succeeded" => ended(s, session, End::Done),
        "session.execution.failed" => ended(s, session, End::Failed),
        "session.execution.interrupted" => {
            ended(s, session, if data["reason"] == "user" { End::Stopped } else { End::Failed });
        }
        "session.step.ended" => {
            let tokens = &data["tokens"];
            let count = |v: &Value| v.as_f64().map_or(0, |n| n.max(0.0) as u64);
            let model = s
                .session_untracked(session)
                .and_then(|info| info.model.as_deref())
                .map_or_else(String::new, |m| format!("{}/{}", m.provider.as_str(), m.id.as_str()));
            signal(
                s,
                Signal::Step {
                    session,
                    model: if model == "/" { "" } else { &model },
                    input: count(&tokens["input"]),
                    output: count(&tokens["output"]).saturating_add(count(&tokens["reasoning"])),
                    cached: count(&tokens["cache"]["read"]),
                    cache_written: count(&tokens["cache"]["write"]),
                },
            );
        }
        "session.compaction.started" => {
            let used = crate::view::context_used(s, session).and_then(|u| u.percent);
            if data["reason"] == "manual" && used.is_some_and(|percent| percent < 50) {
                did(s, "prevoyant");
            }
        }
        "session.compaction.ended" => signal(s, Signal::Compacted { session, by_hand: data["reason"] == "manual" }),
        "session.revert.staged" => signal(s, Signal::Undone { session }),
        "session.revert.cleared" => signal(s, Signal::Redone { session }),
        "session.skill.activated" => {
            let name = data["name"].as_str().or_else(|| data["id"].as_str()).unwrap_or("");
            signal(s, Signal::Skill { name });
        }
        "mcp.status.changed" => hint(Hint::McpMoved),
        "session.shell.started" => {
            did(s, "bang");
            let shell = &data["shell"];
            if shell["command"].as_str().is_some_and(is_test_command) {
                begin(shell["id"].as_str().unwrap_or(session), Awaited::Tests);
            }
        }
        "session.shell.ended" => {
            let shell = &data["shell"];
            let call = shell["id"].as_str().unwrap_or(session);
            if let Some(exit) = shell["exit"].as_i64().filter(|_| end(call) == Some(Awaited::Tests)) {
                signal(s, Signal::Tests { session, passed: exit == 0 });
            }
        }
        "session.inbox.enqueued" | "session.inbox.delivery.changed" => {
            let item = if ty.ends_with("enqueued") { &data["item"] } else { data };
            if ty.ends_with("enqueued") && item["type"] != "user" {
                return;
            }
            // At rest a prompt goes through the inbox too, and starts at once.
            if !rune::Tracked::untracked(&s.running).contains(session) {
                return;
            }
            match Delivery::parse(&item["delivery"]) {
                Some(Delivery::Steer) => did(s, "virage"),
                Some(Delivery::Queue) => {
                    let queued = s.inboxes.get(session).map_or(0, |inbox| inbox.queued().count());
                    signal(s, Signal::Queued(queued as u64));
                }
                _ => {}
            }
        }
        "rpc.opencode.goal.changed" => {
            let payload = if data["goal"].is_null() { &data["data"] } else { data };
            match payload["goal"]["status"].as_str() {
                Some("complete") => {
                    did(s, "but");
                    did(s, "but1");
                }
                Some(_) => did(s, "but"),
                None => {}
            }
        }
        _ => {}
    }
}

/// Counts the sessions and the subagents at work, `session` included: its event may come before
/// the window's own set holds it.
fn at_work(s: &App, session: &str) {
    let running = rune::Tracked::untracked(&s.running);
    let all = running.iter().map(String::as_str).filter(|id| *id != session).chain(std::iter::once(session));
    let (mut roots, mut siblings) = (0, 0);
    let family = s.root_of(session);
    for id in all {
        let root = s.root_of(id);
        if root == id {
            roots += 1;
        } else if root == family {
            siblings += 1;
        }
    }
    signal(s, Signal::Running(roots));
    signal(s, Signal::Subagents(siblings));
}

/// A tool call started or ended, as the server's copy takes it.
pub fn tool(s: &App, ev: &PreparedToolEvent) {
    if !s.persists() {
        return;
    }
    let session = ev.session_id.as_str();
    // A session nobody watches sends only the tool's header (`PreparedToolEvent::payload`): nothing to count.
    let Some(payload) = &ev.payload else { return };
    match payload {
        PreparedToolPayload::InputStarted(_) => {}
        PreparedToolPayload::Called(called) => {
            // A script counts by the tools it calls, known once it ends.
            if let Some(name) = payload.name().filter(|name| *name != "execute") {
                used(s, session, name);
            }
            if payload.name() == Some("skill")
                && let Some(name) = called.skill()
            {
                signal(s, Signal::Skill { name });
            }
            if called.command().is_some_and(is_test_command) {
                begin(&ev.id, Awaited::Tests);
            }
            if payload.name() == Some("todowrite") {
                begin(&ev.id, Awaited::Plan(plan(&opencode_feature_timeline_extras::todos::parse(&called.input()))));
            }
        }
        PreparedToolPayload::Finished(finish) => {
            let summary = finish.summary();
            if finish.ok {
                let edits: Vec<_> = summary
                    .files()
                    .iter()
                    .filter(|f| f.status != Some(FileChangeStatus::Deleted) || f.deletions > 0)
                    .map(|f| Edit {
                        path: &f.file,
                        created: f.status.map_or(f.deletions == 0, |status| status == FileChangeStatus::Added),
                        added: f.additions,
                        removed: f.deletions,
                    })
                    .collect();
                signal(s, Signal::Edited { session, edits: &edits });
            }
            match end(&ev.id) {
                Some(Awaited::Tests) => {
                    let passed = if finish.ok { summary.exit().map(|exit| exit == 0) } else { Some(false) };
                    if let Some(passed) = passed {
                        signal(s, Signal::Tests { session, passed });
                    }
                }
                Some(Awaited::Plan(plan)) if finish.ok => signal(s, Signal::Plan { session, plan }),
                Some(Awaited::Plan(_)) | None => {}
            }
            if let Some(script) = summary.execute() {
                inner(s, session, script, finish);
            }
            if summary.error().is_some_and(mentions_not_found) {
                did(s, "e404");
            }
        }
    }
}

fn used(s: &App, session: &str, name: &str) {
    signal(s, Signal::Tool { session, name });
    if name.starts_with("browser") {
        did(s, "pilote");
    }
}

/// What a Code Mode script called: the server names each call, and says how a command or a request
/// ended only through what the script answers.
fn inner(s: &App, session: &str, script: &ExecuteSummary, finish: &PreparedToolFinish) {
    let Some(calls) = script.collapsed.as_deref() else {
        // Too many calls for the app to keep each: their kinds are still known.
        let kinds = &script.script;
        let met = [
            (kinds.reads, "read"),
            (kinds.searches, "grep"),
            (kinds.commands, "shell"),
            (kinds.edits, "edit"),
            (kinds.subagents, "subagent"),
        ];
        for (_, name) in met.into_iter().filter(|(count, _)| *count > 0) {
            used(s, session, name);
        }
        return;
    };
    for call in calls {
        used(s, session, &call.tool);
    }
    let answer = || finish.output_prefix(ANSWER_BYTES);
    if calls.iter().any(|call| &*call.tool == "webfetch") && answer().is_some_and(|text| mentions_not_found(&text)) {
        did(s, "e404");
    }
    let mut tests = calls.iter().filter(|call| call.input_summary.command().is_some_and(is_test_command)).peekable();
    if tests.peek().is_none() {
        return;
    }
    let passed = if tests.any(|call| call.status != CollapsedCallStatus::Completed) {
        Some(false)
    } else {
        answer().and_then(|text| tests_passed(&text))
    };
    if let Some(passed) = passed {
        signal(s, Signal::Tests { session, passed });
    }
}

/// Where `todos` stand, as the pill over the composer shows them (`todos::shown_todos`).
fn plan(todos: &[Todo]) -> Plan {
    if todos.iter().any(|todo| !todo.finished()) {
        Plan::Open
    } else if !todos.is_empty() && todos.iter().all(|todo| todo.status == Status::Completed) {
        Plan::Done
    } else {
        Plan::Dropped
    }
}

fn begin(call: &str, awaited: Awaited) {
    CALLS.with_borrow_mut(|calls| {
        if calls.len() >= AWAITED {
            calls.pop_front();
        }
        calls.push_back((call.into(), awaited));
    });
}

/// What `call`, now ended, counts for; it is forgotten.
fn end(call: &str) -> Option<Awaited> {
    CALLS.with_borrow_mut(|calls| calls.iter().position(|(id, _)| &**id == call).and_then(|at| calls.remove(at)).map(|(_, awaited)| awaited))
}
