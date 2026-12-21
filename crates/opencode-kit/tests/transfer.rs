//! Export and import of whole sessions (the fork's export/import bar), against a local server
//! that answers as OpenCode's does. No real server and no network beyond loopback.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::thread;

use opencode_kit::async_task::block_on_fast;
use opencode_kit::client::Server;
use serde_json::{Value, json};

/// What the server received: method, path and body.
type Log = Arc<Mutex<Vec<(String, String, String)>>>;

/// Starts a server on a free loopback port that answers each request with `route`.
fn serve(route: fn(&str, &str, &str) -> (u16, Value)) -> (Server, Log) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let log: Log = Arc::default();
    let seen = log.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            answer(stream, route, &seen);
        }
    });
    (Server::anonymous(&base), log)
}

fn answer(mut stream: TcpStream, route: fn(&str, &str, &str) -> (u16, Value), log: &Log) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = line.split_whitespace();
    let (method, path) = (parts.next().unwrap_or("").to_owned(), parts.next().unwrap_or("").to_owned());
    let mut length = 0;
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        let header = header.trim_end();
        if header.is_empty() {
            break;
        }
        if let Some((name, value)) = header.split_once(':')
            && name.eq_ignore_ascii_case("content-length")
        {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let body = String::from_utf8(body).unwrap();
    let (status, reply) = route(&method, &path, &body);
    log.lock().unwrap().push((method, path, body));
    let reply = reply.to_string();
    let head = format!(
        "HTTP/1.1 {status} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        reply.len()
    );
    // The client may have hung up: its own assertions say what it got.
    stream.write_all(head.as_bytes()).and_then(|()| stream.write_all(reply.as_bytes())).and_then(|()| stream.flush()).ok();
}

#[test]
fn session_ids_follow_every_page() {
    fn route(_: &str, path: &str, _: &str) -> (u16, Value) {
        let page = |from: usize, n: usize| (from..from + n).map(|i| json!({ "id": format!("ses_{i}") })).collect::<Vec<_>>();
        if path.contains("cursor=next%201") {
            (200, json!({ "data": page(200, 3), "cursor": { "next": null } }))
        } else {
            (200, json!({ "data": page(0, 200), "cursor": { "next": "next 1" } }))
        }
    }
    let (server, log) = serve(route);
    let ids = block_on_fast(server.session_ids()).unwrap();
    assert_eq!(ids.len(), 203);
    assert_eq!(ids[0], "ses_0");
    assert_eq!(ids[202], "ses_202");
    let paths: Vec<_> = log.lock().unwrap().iter().map(|(_, p, _)| p.clone()).collect();
    assert_eq!(paths, ["/api/session?limit=200", "/api/session?cursor=next%201&limit=200"]);
}

#[test]
fn a_session_is_exported_with_its_messages_in_order() {
    fn route(_: &str, path: &str, _: &str) -> (u16, Value) {
        if path == "/api/session/ses_a" {
            (200, json!({ "data": { "id": "ses_a", "title": "Plan" } }))
        } else if path.contains("cursor=c2") {
            (200, json!({ "data": [{ "info": { "id": "msg_2" } }], "cursor": { "next": null } }))
        } else if path.starts_with("/api/session/ses_a/message") {
            (200, json!({ "data": [{ "info": { "id": "msg_1" } }], "cursor": { "next": "c2" } }))
        } else {
            (404, json!({ "error": "not found" }))
        }
    }
    let (server, _) = serve(route);
    let doc = block_on_fast(server.session_transfer("ses_a")).unwrap().expect("the session exists");
    assert_eq!(doc["info"]["id"], "ses_a");
    let ids: Vec<_> = doc["messages"].as_array().unwrap().iter().map(|m| m["info"]["id"].as_str().unwrap()).collect();
    assert_eq!(ids, ["msg_1", "msg_2"]);
}

#[test]
fn a_missing_session_exports_nothing() {
    fn route(_: &str, _: &str, _: &str) -> (u16, Value) {
        (404, json!({ "error": "not found" }))
    }
    let (server, _) = serve(route);
    assert_eq!(block_on_fast(server.session_transfer("ses_gone")).unwrap(), None);
}

#[test]
fn an_import_posts_the_whole_document() {
    fn route(method: &str, path: &str, _: &str) -> (u16, Value) {
        match (method, path) {
            ("POST", "/api/experimental/session/import") => (200, json!({ "data": true })),
            _ => (404, json!({ "error": "not found" })),
        }
    }
    let (server, log) = serve(route);
    let doc = json!({ "info": { "id": "ses_a" }, "messages": [{ "info": { "id": "msg_1" } }] });
    block_on_fast(server.import_session(&doc)).unwrap();
    let log = log.lock().unwrap();
    assert_eq!(log.len(), 1);
    let sent: Value = serde_json::from_str(&log[0].2).unwrap();
    assert_eq!(sent, doc);
}

#[test]
fn an_existing_session_is_refused() {
    fn route(_: &str, _: &str, _: &str) -> (u16, Value) {
        (409, json!({ "error": "exists" }))
    }
    let (server, _) = serve(route);
    let err = block_on_fast(server.import_session(&json!({ "info": { "id": "ses_a" }, "messages": [] }))).unwrap_err();
    assert_eq!(err.status(), Some(409));
}
