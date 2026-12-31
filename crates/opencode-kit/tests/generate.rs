//! One-shot text generation (the composer's prompt rewrite), against a local server that answers
//! as OpenCode's does. No real server and no network beyond loopback.

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use opencode_kit::async_task::block_on_fast;
use opencode_kit::client::Server;
use serde_json::{Value, json};

/// A server that answers one request with `reply`, and hands over that request's line and body.
fn serve(reply: Value) -> (Server, Receiver<(String, String)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let (sent, received) = channel();
    thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut request = String::new();
        reader.read_line(&mut request).unwrap();
        let mut length = 0;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            if header.trim_end().is_empty() {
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
        sent.send((request.trim_end().to_owned(), String::from_utf8(body).unwrap())).unwrap();
        let reply = reply.to_string();
        write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}", reply.len()).unwrap();
    });
    (Server::anonymous(&base), received)
}

#[test]
fn the_prompt_is_sent_and_the_text_comes_back_trimmed() {
    let (server, received) = serve(json!({ "data": { "text": "  Répare le bouton.\n" } }));
    assert_eq!(block_on_fast(server.generate_text("répare", None)).unwrap(), "Répare le bouton.");
    let (request, body) = received.recv().unwrap();
    assert!(request.starts_with("POST /api/experimental/generate/text "), "{request}");
    assert_eq!(serde_json::from_str::<Value>(&body).unwrap(), json!({ "prompt": "répare" }));
}

#[test]
fn a_blank_answer_comes_back_empty() {
    let (server, _received) = serve(json!({ "data": { "text": " " } }));
    assert_eq!(block_on_fast(server.generate_text("répare", None)).unwrap(), "");
}
