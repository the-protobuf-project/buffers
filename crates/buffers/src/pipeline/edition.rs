//! Refuses the editions the old compiler refused.
//!
//! The Go tool's compiler read edition 2023 and stopped at 2024 with a sentence
//! that names the line and column of the edition string. kiln reads both, so
//! the files are checked after it has run, and the position is found in the
//! text of the file.

use kiln_abi::google::protobuf::Edition;
use kiln_abi::plugin::Gen;

/// The text of the refusal of an edition value, without a position.
pub fn refusal(value: &str) -> String {
    format!("edition value \"{value}\" not recognized; should be one of [\"2023\"]")
}

/// A reader of proto text that counts lines and columns, 1-based, with a tab
/// advancing to the next multiple of 8 as the old compiler counted it.
struct Cursor {
    chars: Vec<char>,
    at: usize,
    line: usize,
    col: usize,
}

impl Cursor {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.at + ahead).copied()
    }

    fn bump(&mut self) -> Option<char> {
        let c = self.peek(0)?;
        self.at += 1;
        match c {
            '\n' => (self.line, self.col) = (self.line + 1, 1),
            '\t' => self.col = (self.col - 1) / 8 * 8 + 9,
            _ => self.col += 1,
        }
        Some(c)
    }

    /// Skips white space and comments.
    fn skip_trivia(&mut self) {
        while let Some(c) = self.peek(0) {
            if c.is_whitespace() {
                self.bump();
            } else if c == '/' && self.peek(1) == Some('/') {
                while self.peek(0).is_some_and(|d| d != '\n') {
                    self.bump();
                }
            } else if c == '/' && self.peek(1) == Some('*') {
                self.bump();
                self.bump();
                while self.peek(0).is_some()
                    && !(self.peek(0) == Some('*') && self.peek(1) == Some('/'))
                {
                    self.bump();
                }
                self.bump();
                self.bump();
            } else {
                break;
            }
        }
    }
}

/// The position of the edition string in the text of a proto, from the
/// statement `edition = "..."` that opens the file.
pub fn edition_position(text: &str) -> Option<(usize, usize)> {
    let mut cur = Cursor {
        chars: text.chars().collect(),
        at: 0,
        line: 1,
        col: 1,
    };
    cur.skip_trivia();
    for want in "edition".chars() {
        (cur.bump()? == want).then_some(())?;
    }
    cur.skip_trivia();
    (cur.bump()? == '=').then_some(())?;
    cur.skip_trivia();
    matches!(cur.peek(0), Some('"' | '\'')).then_some((cur.line, cur.col))
}

/// The value of the edition string that starts at `at` (line and column,
/// 1-based) in `text`: string literals side by side make one value.
pub fn literal_at(text: &str, at: (usize, usize)) -> Option<String> {
    let first: String = text
        .lines()
        .nth(at.0.checked_sub(1)?)?
        .chars()
        .skip(at.1.checked_sub(1)?)
        .collect();
    let rest: Vec<&str> = text.lines().skip(at.0).collect();
    let mut tail = first;
    tail.push('\n');
    tail.push_str(&rest.join("\n"));
    let mut value = String::new();
    let mut found = false;
    let mut chars = tail.chars().peekable();
    loop {
        while chars.next_if(|c| c.is_whitespace()).is_some() {}
        let Some(quote) = chars.next_if(|c| matches!(c, '"' | '\'')) else {
            break;
        };
        found = true;
        value.extend(chars.by_ref().take_while(|c| *c != quote));
    }
    found.then_some(value)
}

/// Fails with the compile error of the first file in an edition the old
/// compiler did not read. `source` reads the text of a proto by its name.
pub fn check(g: &Gen, source: &dyn Fn(&str) -> Option<String>) -> Result<(), String> {
    for f in g.files() {
        let year = match g.edition(f.name()) {
            Edition::Edition2024 => "2024",
            Edition::Edition2026 => "2026",
            _ => continue,
        };
        let refusal = refusal(year);
        let at = source(f.name()).and_then(|t| edition_position(&t));
        return Err(match at {
            Some((l, c)) => format!("compile: {}:{l}:{c}: {refusal}", f.name()),
            None => format!("compile: {}: {refusal}", f.name()),
        });
    }
    Ok(())
}
