//! Generated files carry no separator comments (`// ----`, `// ====`,
//! `// -- section --`) and no TODO, FIXME or XXX: output people commit is not a
//! place for scaffolding or a to-do list. The goldens and the committed examples
//! are everything the plugin writes, so checking them checks it.

use crate::harness::{read_tree, repo_root};
use std::path::Path;

/// Whether a line starts like a comment of some language the targets write.
fn is_comment(line: &str) -> bool {
    let t = line.trim_start();
    ["//", "#", "--", "/*", "*", "<!--"]
        .iter()
        .any(|p| t.starts_with(p))
}

/// Whether a line holds four dashes or equals signs in a row, or two box-drawing
/// lines in a row.
fn is_separator(line: &str) -> bool {
    let mut run = (' ', 0);
    for c in line.chars() {
        run = if c == run.0 { (c, run.1 + 1) } else { (c, 1) };
        let need = match c {
            '-' | '=' => 4,
            '\u{2500}' | '\u{2501}' => 2,
            _ => usize::MAX,
        };
        if run.1 >= need {
            return true;
        }
    }
    false
}

/// Whether a line holds TODO, FIXME or XXX as a word.
fn has_todo(line: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    ["TODO", "FIXME", "XXX"].iter().any(|m| {
        line.match_indices(m).any(|(i, _)| {
            !line[..i].chars().next_back().is_some_and(word)
                && !line[i + m.len()..].chars().next().is_some_and(word)
        })
    })
}

/// Whether a path is output of this plugin: a golden file or one of the examples,
/// not protoc's own output, nor a binary descriptor set, nor what flatc, capnp and
/// thrift write to `_lang` (`just langs`; git ignores it).
fn checked(path: &str) -> bool {
    if path.contains("/_lang/") {
        return false;
    }
    if path.contains("testdata/") && !path.contains("/golden/") {
        return false;
    }
    !path.contains(".pb.") && !path.contains("_pb2") && !path.ends_with(".binpb")
}

/// The problems of one tree of files.
fn problems(root: &Path) -> (usize, Vec<String>) {
    let tree = read_tree(root);
    let mut out = Vec::new();
    for (rel, body) in &tree {
        let path = format!("{}/{rel}", root.display());
        if !checked(&path) {
            continue;
        }
        for (i, line) in String::from_utf8_lossy(body).lines().enumerate() {
            if is_comment(line) && is_separator(line) {
                out.push(format!(
                    "{path}:{}: separator comment: {}",
                    i + 1,
                    line.trim()
                ));
            }
            if has_todo(line) {
                out.push(format!("{path}:{}: to-do marker: {}", i + 1, line.trim()));
            }
        }
    }
    (tree.len(), out)
}

#[test]
fn generated_files_have_no_separators_and_no_todo_markers() {
    let root = repo_root();
    for dir in ["testdata/golden", "examples/generated"] {
        let (files, found) = problems(&root.join(dir));
        assert!(files > 0, "no files under {dir}");
        assert!(found.is_empty(), "{}", found.join("\n"));
    }
}

#[test]
fn the_style_checks_see_what_they_are_for() {
    assert!(is_comment("  // ----") && is_separator("// ===="));
    assert!(is_separator("# \u{2500}\u{2500} section") && !is_separator("a - b -- c ---"));
    assert!(has_todo("x TODO y") && !has_todo("TODOS") && !has_todo("_XXX"));
}
