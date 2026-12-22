//! Edits one setting of an `opencode.json` / `opencode.jsonc` in place, keeping the user's comments,
//! key order and layout, as the server's own `editConfigJson` does (`packages/core/src/config.ts`).
//!
//! Every edit is checked: the new text must parse to the old value with only that setting changed,
//! or the edit is refused and the caller writes nothing.

use serde_json::{Map, Value};

/// A member of an object: byte offsets in the file.
struct Member {
    key: usize,
    value: std::ops::Range<usize>,
    /// The comma after the value.
    comma: Option<usize>,
}

struct Object {
    /// The closing brace.
    close: usize,
    members: Vec<(String, Member)>,
}

impl Object {
    /// The member JSON parsers keep: the last of that name.
    fn position(&self, key: &str) -> Option<usize> {
        self.members.iter().rposition(|(name, _)| name == key)
    }
}

/// The value a JSONC text holds; an empty file holds `{}`.
pub fn parse(text: &str) -> Result<Value, String> {
    let plain = without_comments(text);
    if plain.trim().is_empty() {
        return Ok(Value::Object(Map::new()));
    }
    serde_json::from_str(&without_trailing_commas(&plain)).map_err(|e| e.to_string())
}

/// `text` with `section.key` set to `value`, or removed when `None`. `section` is created when the
/// file has none.
pub fn set(text: &str, section: &str, key: &str, value: Option<&Value>) -> Result<String, String> {
    let mut want = parse(text)?;
    let root = want.as_object_mut().ok_or("the file is not a JSON object")?;
    let before = root.get(section).cloned();
    match value {
        Some(value) => {
            let inner = root.entry(section).or_insert_with(|| Value::Object(Map::new()));
            let inner = inner.as_object_mut().ok_or_else(|| format!("\"{section}\" is not an object"))?;
            inner.insert(key.to_owned(), value.clone());
        }
        None => {
            if let Some(inner) = root.get_mut(section).and_then(Value::as_object_mut) {
                inner.remove(key);
            }
        }
    }
    if root.get(section) == before.as_ref() {
        return Ok(text.to_owned());
    }
    let out = edit(text, section, key, value).ok_or("the file has an unexpected layout")?;
    if parse(&out).as_ref() != Ok(&want) {
        return Err("the file has an unexpected layout".to_owned());
    }
    Ok(out)
}

fn edit(text: &str, section: &str, key: &str, value: Option<&Value>) -> Option<String> {
    let plain = without_comments(text);
    if plain.trim().is_empty() {
        let mut out = text.to_owned();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("{{\n  {}\n}}\n", section_member(section, key, value?)));
        return Some(out);
    }
    let bytes = plain.as_bytes();
    let root = object(bytes, skip_space(bytes, 0))?;
    let Some(at) = root.position(section) else {
        return Some(insert(text, &root, &section_member(section, key, value?)));
    };
    let inner = object(bytes, root.members[at].1.value.start)?;
    match (inner.position(key), value) {
        (Some(i), Some(value)) => {
            let span = inner.members[i].1.value.clone();
            Some(format!("{}{value}{}", &text[..span.start], &text[span.end..]))
        }
        (Some(i), None) => Some(remove(text, &inner, i)),
        (None, Some(value)) => Some(insert(text, &inner, &member(key, value))),
        (None, None) => Some(text.to_owned()),
    }
}

fn member(key: &str, value: &Value) -> String {
    format!("{}: {value}", Value::String(key.to_owned()))
}

fn section_member(section: &str, key: &str, value: &Value) -> String {
    format!("{}: {{ {} }}", Value::String(section.to_owned()), member(key, value))
}

/// Adds `member` at the end of an object, on its own line where the object spans lines.
fn insert(text: &str, object: &Object, member: &str) -> String {
    let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let last = object.members.last().map(|(_, m)| m);
    let close_line = line_start(text, object.close);
    let close_indent = &text[close_line..object.close];
    let own_line = close_line > 0 && close_indent.chars().all(char::is_whitespace);
    // The comma the last member needs goes right after its value, before any comment.
    let (comma_at, comma) = match last {
        Some(m) if m.comma.is_none() => (m.value.end, ","),
        _ => (object.close, ""),
    };
    if own_line {
        let indent = last
            .map(|m| &text[line_start(text, m.key)..m.key])
            .filter(|s| s.chars().all(char::is_whitespace))
            .map_or_else(|| format!("{close_indent}  "), str::to_owned);
        let comma_at = comma_at.min(close_line);
        return format!(
            "{}{comma}{}{indent}{member}{newline}{}",
            &text[..comma_at],
            &text[comma_at..close_line],
            &text[close_line..],
        );
    }
    match last {
        Some(m) => {
            let at = m.comma.map_or(m.value.end, |c| c + 1);
            format!("{}{comma} {member}{}", &text[..at], &text[at..])
        }
        None if close_line == 0 && text[..object.close].trim() == "{" => {
            format!("{{{newline}  {member}{newline}{}", &text[object.close..])
        }
        None => format!("{}{member}{}", &text[..object.close], &text[object.close..]),
    }
}

/// Takes member `i` out with one comma, and its line when nothing else is on it.
fn remove(text: &str, object: &Object, i: usize) -> String {
    let m = &object.members[i].1;
    let before_comma = match m.comma {
        Some(_) => None,
        None => i.checked_sub(1).and_then(|p| object.members[p].1.comma),
    };
    let mut start = m.key;
    let mut end = m.comma.map_or(m.value.end, |c| c + 1);
    // Text between the value and its comma is a comment or space: it goes with the member.
    let line = line_start(text, start);
    let rest = text[end..].find('\n').map_or(text.len(), |n| end + n + 1);
    if line > 0 && text[line..start].trim().is_empty() && text[end..rest].trim().is_empty() {
        (start, end) = (line, rest);
    } else if m.comma.is_some() {
        end += text[end..].len() - text[end..].trim_start_matches([' ', '\t']).len();
    }
    match before_comma {
        Some(c) => {
            let between = &text[c + 1..start];
            // Only a gap on the same line: `{ "a": 1, "b": 2 }` loses it with the comma.
            let between = if between.contains('\n') { between } else { between.trim_end() };
            format!("{}{between}{}", &text[..c], &text[end..])
        }
        None => format!("{}{}", &text[..start], &text[end..]),
    }
}

fn line_start(text: &str, at: usize) -> usize {
    text[..at].rfind('\n').map_or(0, |n| n + 1)
}

/// The members of the object that opens at `at`, in comment-free text.
fn object(s: &[u8], at: usize) -> Option<Object> {
    if s.get(at) != Some(&b'{') {
        return None;
    }
    let mut members = Vec::new();
    let mut i = skip_space(s, at + 1);
    loop {
        if s.get(i) == Some(&b'}') {
            return Some(Object { close: i, members });
        }
        let key = i;
        let key_end = value_end(s, key)?;
        let name: String = serde_json::from_slice(&s[key..key_end]).ok()?;
        i = skip_space(s, key_end);
        if s.get(i) != Some(&b':') {
            return None;
        }
        let start = skip_space(s, i + 1);
        let end = value_end(s, start)?;
        i = skip_space(s, end);
        let comma = (s.get(i) == Some(&b',')).then_some(i);
        members.push((name, Member { key, value: start..end, comma }));
        match comma {
            Some(c) => i = skip_space(s, c + 1),
            None if s.get(i) == Some(&b'}') => {}
            None => return None,
        }
    }
}

fn skip_space(s: &[u8], mut i: usize) -> usize {
    while s.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}

/// The offset after the string, object, array or word at `at`.
fn value_end(s: &[u8], at: usize) -> Option<usize> {
    let mut depth = 0usize;
    let mut i = at;
    while let Some(&b) = s.get(i) {
        match b {
            b'"' => {
                i = string_end(s, i);
                if depth == 0 {
                    return Some(i);
                }
                continue;
            }
            b'{' | b'[' => depth += 1,
            b'}' | b']' if depth == 0 => return (i > at).then_some(i),
            b'}' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            b',' | b':' if depth == 0 => return (i > at).then_some(i),
            _ if depth == 0 && b.is_ascii_whitespace() => return (i > at).then_some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

/// The offset after the string that opens at `at`.
fn string_end(s: &[u8], at: usize) -> usize {
    let mut i = at + 1;
    while let Some(&b) = s.get(i) {
        match b {
            b'\\' => i += 2,
            b'"' => return i + 1,
            _ => i += 1,
        }
    }
    s.len()
}

/// `text` with its comments and byte order mark as spaces, so every offset stays the same.
fn without_comments(text: &str) -> String {
    let mut out = text.as_bytes().to_vec();
    if out.starts_with(b"\xef\xbb\xbf") {
        out[..3].fill(b' ');
    }
    let mut i = 0;
    while i < out.len() {
        let end = match (out[i], out.get(i + 1)) {
            (b'"', _) => {
                i = string_end(&out, i);
                continue;
            }
            (b'/', Some(b'/')) => out[i..].iter().position(|&b| b == b'\n').map_or(out.len(), |n| i + n),
            (b'/', Some(b'*')) => {
                out[i + 2..].windows(2).position(|w| w == b"*/").map_or(out.len(), |n| i + n + 4)
            }
            _ => {
                i += 1;
                continue;
            }
        };
        for b in &mut out[i..end] {
            if !matches!(*b, b'\n' | b'\r') {
                *b = b' ';
            }
        }
        i = end;
    }
    // Whole characters became spaces, so this is UTF-8 still.
    String::from_utf8(out).unwrap_or_default()
}

/// Comment-free `text` without the commas before a closing bracket.
fn without_trailing_commas(text: &str) -> String {
    let mut out = text.as_bytes().to_vec();
    let mut i = 0;
    while i < out.len() {
        match out[i] {
            b'"' => {
                i = string_end(&out, i);
                continue;
            }
            b',' if matches!(out.get(skip_space(&out, i + 1)), Some(b'}' | b']')) => out[i] = b' ',
            _ => {}
        }
        i += 1;
    }
    String::from_utf8(out).unwrap_or_default()
}

#[cfg(test)]
#[path = "jsonc_tests.rs"]
mod tests;
