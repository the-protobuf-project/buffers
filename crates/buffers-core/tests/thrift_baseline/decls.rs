//! The top-level declarations of a .thrift file, and whether two files hold the
//! same ones in another order.

use crate::targetkit::strip_header;

/// A file split into its header lines (namespaces and includes) and its
/// declarations, each with the comments before it and ending at its closing brace.
fn split(text: &[u8]) -> (Vec<String>, Vec<String>) {
    let text = String::from_utf8_lossy(&strip_header(text)).into_owned();
    let mut lines = text.lines().peekable();
    let mut head = Vec::new();
    while let Some(l) = lines.peek() {
        if l.is_empty() || l.starts_with("namespace ") || l.starts_with("include ") {
            head.push(l.to_string());
            lines.next();
        } else {
            break;
        }
    }
    let (mut decls, mut cur) = (Vec::new(), Vec::new());
    for l in lines {
        if cur.is_empty() && l.is_empty() {
            continue;
        }
        cur.push(l);
        if l == "}" {
            decls.push(cur.join("\n"));
            cur.clear();
        }
    }
    if !cur.is_empty() {
        decls.push(cur.join("\n"));
    }
    (head, decls)
}

/// Whether `got` is `want` with its declarations in another order: the same
/// header, the same declarations byte for byte, and a different sequence.
pub fn reordered(name: &str, want: &[u8], got: &[u8]) -> Result<(), String> {
    if !name.ends_with(".thrift") {
        return Err("a file that is not .thrift differs".into());
    }
    let ((wh, wd), (gh, gd)) = (split(want), split(got));
    if wh != gh {
        return Err("the header lines differ".into());
    }
    let (mut ws, mut gs) = (wd.clone(), gd.clone());
    ws.sort();
    gs.sort();
    if ws != gs {
        return Err("the declarations differ, not only their order".into());
    }
    if wd == gd {
        return Err("same declarations in the same order".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::reordered;

    const A: &[u8] = b"namespace * p\n\nstruct A {\n}\n\nstruct B {\n  1: A a\n}\n";
    const B: &[u8] = b"namespace * p\n\nstruct B {\n  1: A a\n}\n\nstruct A {\n}\n";

    #[test]
    fn another_order_passes_and_the_same_one_does_not() {
        assert!(reordered("x.thrift", A, B).is_ok());
        assert!(reordered("x.thrift", A, A).is_err());
        assert!(reordered("x.txt", A, B).is_err());
    }

    #[test]
    fn a_changed_declaration_or_header_does_not_pass() {
        let c = b"namespace * q\n\nstruct B {\n  1: A a\n}\n\nstruct A {\n}\n";
        let d = b"namespace * p\n\nstruct B {\n  2: A a\n}\n\nstruct A {\n}\n";
        assert!(reordered("x.thrift", A, c).is_err());
        assert!(reordered("x.thrift", A, d).is_err());
    }
}
