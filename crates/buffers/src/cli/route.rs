//! Finds the command a command line names, the way cobra's `Find` does, so that
//! flags may stand before the command and a flag's value is never taken for one.

use clap::Command;

/// Drops the flags from a word list as cobra does when it looks for a command.
///
/// At that point no flag is declared yet, so every `-x` and `--flag` without an
/// `=` is taken to own the word after it, and the search stops when only one
/// word is left after such a flag.
fn strip_flags(args: &[String]) -> Vec<String> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let s = &args[i];
        i += 1;
        if s == "--" {
            break;
        }
        let long = s.starts_with("--") && !s.contains('=');
        let short = s.starts_with('-') && !s.contains('=') && s.len() == 2;
        if long || short {
            if args.len() - i <= 1 {
                break;
            }
            i += 1;
        } else if !s.is_empty() && !s.starts_with('-') {
            words.push(s.clone());
        }
    }
    words
}

/// The Levenshtein distance between two words, ignoring case.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (
        a.to_lowercase().chars().collect(),
        b.to_lowercase().chars().collect(),
    );
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let next = (row[j + 1] + 1).min(row[j] + 1).min(prev + cost);
            prev = row[j + 1];
            row[j + 1] = next;
        }
    }
    row[b.len()]
}

/// The commands near a mistyped one: within two edits, or sharing its prefix.
fn suggestions(root: &Command, typed: &str) -> String {
    let near: Vec<&str> = root
        .get_subcommands()
        .map(Command::get_name)
        .filter(|name| *name != "help")
        .filter(|name| {
            distance(typed, name) <= 2 || name.to_lowercase().starts_with(&typed.to_lowercase())
        })
        .collect();
    if near.is_empty() {
        return String::new();
    }
    let lines: String = near.iter().map(|n| format!("\t{n}\n")).collect();
    format!("\n\nDid you mean this?\n{lines}")
}

/// Rewrites `args` so that the command names come first, then the rest. A word
/// that names no command of the root is an error, worded as cobra words it.
pub fn route(root: &Command, args: &[String]) -> Result<Vec<String>, String> {
    let mut cmd = root;
    let mut path: Vec<String> = Vec::new();
    let mut rest = args.to_vec();
    while let Some(first) = strip_flags(&rest).first() {
        let Some(sub) = cmd.find_subcommand(first) else {
            if path.is_empty() {
                return Err(format!(
                    "unknown command \"{first}\" for \"{}\"{}\nRun '{} --help' for usage.",
                    root.get_name(),
                    suggestions(root, first),
                    root.get_name()
                ));
            }
            break;
        };
        if let Some(at) = rest.iter().position(|a| a == first && !a.starts_with('-')) {
            rest.remove(at);
        }
        path.push(sub.get_name().to_string());
        cmd = sub;
    }
    if path.is_empty() {
        // Words left over belong to no command: the root only reads its flags.
        rest = rest
            .into_iter()
            .take_while(|a| a != "--")
            .filter(|a| a.starts_with('-'))
            .collect();
    }
    path.extend(rest);
    Ok(path)
}
