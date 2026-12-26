//! One CSV record, read as Go's `encoding/csv` reads it.
//!
//! pflag splits the value of a string-slice flag with a CSV reader that has no
//! lazy quotes, so a stray quote is an error with a line and a column. Columns
//! count bytes, from 1.

/// What a bare quote in an unquoted field says.
const BARE_QUOTE: &str = "bare \" in non-quoted-field";
/// What a quote that does not close or escape says.
const QUOTE: &str = "extraneous or missing \" in quoted-field";

/// The lines of a text, each with its line end, as the reader sees them: a
/// carriage return before the end is dropped.
struct Lines {
    lines: Vec<Vec<u8>>,
    next: usize,
    /// How many reads were made, empty ones at the end included.
    count: usize,
}

impl Lines {
    fn new(text: &str) -> Lines {
        let lines = text
            .as_bytes()
            .split_inclusive(|b| *b == b'\n')
            .map(|l| {
                let mut l = l.to_vec();
                match l.as_slice() {
                    [.., b'\r', b'\n'] => {
                        l.truncate(l.len() - 2);
                        l.push(b'\n');
                    }
                    [.., b'\r'] => {
                        l.pop();
                    }
                    _ => {}
                }
                l
            })
            .collect();
        Lines {
            lines,
            next: 0,
            count: 0,
        }
    }

    /// The next line, or an empty one at the end.
    fn read(&mut self) -> Vec<u8> {
        self.count += 1;
        self.next += 1;
        self.lines.get(self.next - 1).cloned().unwrap_or_default()
    }
}

/// How many bytes of `line` are its line end.
fn nl(line: &[u8]) -> usize {
    usize::from(line.last() == Some(&b'\n'))
}

/// Go's wording of a parse error.
fn failure(start: usize, line: usize, col: usize, why: &str) -> String {
    if start == line {
        format!("parse error on line {line}, column {col}: {why}")
    } else {
        format!("record on line {start}; parse error on line {line}, column {col}: {why}")
    }
}

/// Splits one record into its fields, or says what is wrong with it.
pub fn record(text: &str) -> Result<Vec<String>, String> {
    let mut src = Lines::new(text);
    let mut line = src.read();
    while !line.is_empty() && line.len() == nl(&line) {
        line = src.read();
    }
    if line.is_empty() {
        return Err("EOF".to_string());
    }
    let start = src.count;
    let (mut at_line, mut col) = (start, 1usize);
    let mut fields: Vec<Vec<u8>> = Vec::new();
    loop {
        if line.first() != Some(&b'"') {
            let comma = line.iter().position(|b| *b == b',');
            let end = comma.unwrap_or(line.len() - nl(&line));
            if let Some(j) = line[..end].iter().position(|b| *b == b'"') {
                return Err(failure(start, src.count, col + j, BARE_QUOTE));
            }
            fields.push(line[..end].to_vec());
            let Some(i) = comma else { break };
            line.drain(..=i);
            col += i + 1;
            continue;
        }
        line.remove(0);
        col += 1;
        let mut field = Vec::new();
        loop {
            if let Some(i) = line.iter().position(|b| *b == b'"') {
                field.extend_from_slice(&line[..i]);
                line.drain(..=i);
                col += i + 1;
                match line.first() {
                    Some(b'"') => {
                        field.push(b'"');
                        line.remove(0);
                        col += 1;
                    }
                    Some(b',') => {
                        line.remove(0);
                        col += 1;
                        fields.push(field);
                        break;
                    }
                    _ if nl(&line) == line.len() => {
                        fields.push(field);
                        return Ok(texts(fields));
                    }
                    _ => return Err(failure(start, src.count, col - 1, QUOTE)),
                }
            } else if !line.is_empty() {
                field.extend_from_slice(&line);
                col += line.len();
                line = src.read();
                if !line.is_empty() {
                    (at_line, col) = (at_line + 1, 1);
                }
            } else {
                return Err(failure(start, at_line, col, QUOTE));
            }
        }
    }
    Ok(texts(fields))
}

/// The fields as text.
fn texts(fields: Vec<Vec<u8>>) -> Vec<String> {
    fields
        .into_iter()
        .map(|f| String::from_utf8_lossy(&f).into_owned())
        .collect()
}
