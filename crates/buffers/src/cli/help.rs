//! Rendering help the way cobra shows it: the long text, usage, then flags.

use clap::Command;

/// Finds the command a path of names leads to, starting at `root`.
pub fn find<'a>(root: &'a Command, path: &[&str]) -> &'a Command {
    let mut cmd = root;
    for name in path {
        match cmd.find_subcommand(name) {
            Some(sub) => cmd = sub,
            None => break,
        }
    }
    cmd
}

/// A copy of the command whose own description is its long one, as cobra shows it.
fn with_long_about(cmd: &Command) -> Command {
    let mut copy = cmd.clone();
    if let Some(long) = cmd.get_long_about() {
        copy = copy.about(long.clone());
    }
    copy
}

/// The help text of the command at `path`.
pub fn render(root: &Command, path: &[&str]) -> String {
    let text = with_long_about(find(root, path)).render_help().to_string();
    let mut text = text.trim_end().to_string();
    text.push('\n');
    text
}

/// Walks a `help` command's words to the command they name: the first word
/// must be a command of the root, later ones descend while they match and are
/// otherwise ignored. A first word that names nothing gives `None`.
pub fn topic<'a>(root: &'a Command, words: &[String]) -> Option<Vec<&'a str>> {
    let mut path = Vec::new();
    let mut cmd = root;
    for word in words.iter().filter(|w| !w.starts_with('-')) {
        match cmd.find_subcommand(word) {
            Some(sub) => {
                path.push(sub.get_name());
                cmd = sub;
            }
            None if path.is_empty() => return None,
            None => break,
        }
    }
    Some(path)
}

/// The text of a `help` for a topic that does not exist, with the root's usage.
pub fn unknown_topic(root: &Command, words: &[String]) -> String {
    let quoted: Vec<String> = words.iter().map(|w| format!("`{w}`")).collect();
    let mut usage = root
        .clone()
        .help_template(
            "{usage-heading}\n  {usage}\n\nAvailable Commands:\n{subcommands}\n{after-help}",
        )
        .render_help()
        .to_string();
    while usage.contains("\n\n\n") {
        usage = usage.replace("\n\n\n", "\n\n");
    }
    usage = usage.trim_end().to_string();
    format!("Unknown help topic [{}]\n{usage}\n", quoted.join(" "))
}
