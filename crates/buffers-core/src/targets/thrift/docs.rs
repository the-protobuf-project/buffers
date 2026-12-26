//! Documentation rendered as a Thrift doc comment.

use crate::emit::Buf;

/// The column a note is wrapped at, so that ` * `, the text and a struct's
/// two-space indent land under eighty.
const DOC_WIDTH: usize = 74;

/// Renders a declaration's documentation as a `/** */` block: the prose as the
/// author wrapped it, then each note wrapped at the doc width after a blank
/// line. Nothing is written when there is neither prose nor a note.
pub fn doc(b: &mut Buf, prose: &str, notes: &[String]) {
    let mut lines: Vec<String> = prose.split('\n').map(str::to_string).collect();
    while lines.last().is_some_and(|l| l.is_empty()) {
        lines.pop();
    }
    for note in notes {
        if !lines.is_empty() {
            lines.push(String::new());
        }
        lines.extend(wrap(note, DOC_WIDTH));
    }
    if lines.is_empty() {
        return;
    }
    b.line("/**");
    for line in &lines {
        if line.is_empty() {
            b.line(" *");
            continue;
        }
        b.line(&format!(" * {}", close_safe(line)));
    }
    b.line(" */");
}

/// Defuses a `*/` inside prose, which would end the doc comment early. A space
/// is inserted because Thrift's lexer has no escape inside a comment.
pub fn close_safe(s: &str) -> String {
    s.replace("*/", "* /")
}

/// Breaks a line greedily at spaces, and returns it untouched when it fits.
pub fn wrap(line: &str, width: usize) -> Vec<String> {
    if line.len() <= width {
        return vec![line.to_string()];
    }
    let mut out = Vec::new();
    let mut cur = String::new();
    for word in line.split_whitespace() {
        if cur.is_empty() {
            cur = word.to_string();
        } else if cur.len() + 1 + word.len() <= width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            out.push(std::mem::replace(&mut cur, word.to_string()));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}
