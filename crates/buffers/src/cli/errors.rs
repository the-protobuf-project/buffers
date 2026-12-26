//! Turns a parse failure into the words and exit code the Go tool used.

use clap::Command;
use clap::error::{ContextKind, ContextValue, Error, ErrorKind};

/// The text of a context entry, when it is a string.
fn context(err: &Error, kind: ContextKind) -> Option<String> {
    match err.get(kind) {
        Some(ContextValue::String(s)) => Some(s.clone()),
        Some(ContextValue::Strings(v)) => v.first().cloned(),
        _ => None,
    }
}

/// The names of the commands a command line walks through, root first.
fn command_path(root: &Command, args: &[String]) -> Vec<String> {
    let mut path = vec![root.get_name().to_string()];
    let mut cmd = root;
    for arg in args.iter().filter(|a| !a.starts_with('-')) {
        match cmd.find_subcommand(arg) {
            Some(sub) => {
                path.push(sub.get_name().to_string());
                cmd = sub;
            }
            None => break,
        }
    }
    path
}

/// The flag name from clap's rendering of an argument, e.g. `--dry-run[=<bool>]`.
fn flag_name(shown: &str) -> &str {
    let end = shown.find(['[', '=', ' ', '<']).unwrap_or(shown.len());
    &shown[..end]
}

/// Says how the user spelled a flag: the typed word that is its short or long form.
fn typed_form(args: &[String], shown: &str, root: &Command) -> String {
    let long = flag_name(shown).to_string();
    let short = root
        .get_subcommands()
        .flat_map(|c| c.get_arguments())
        .find(|a| a.get_long().is_some_and(|l| format!("--{l}") == long))
        .and_then(|a| a.get_short());
    let typed = |form: &str| {
        args.iter()
            .any(|a| a == form || (a.starts_with(form) && form.len() == 2 && !a.starts_with("--")))
    };
    match short {
        Some(c) if typed(&format!("-{c}")) && !args.contains(&long) => {
            format!("'{c}' in -{c}")
        }
        _ => long,
    }
}

/// The message to print after `Error: `.
pub fn describe(err: &Error, args: &[String], root: &Command) -> String {
    let arg = context(err, ContextKind::InvalidArg).unwrap_or_default();
    let path = command_path(root, args);
    match err.kind() {
        ErrorKind::UnknownArgument if arg.starts_with("--") => {
            format!("unknown flag: {}", arg.split('=').next().unwrap_or(&arg))
        }
        ErrorKind::UnknownArgument if arg.starts_with('-') => {
            let c = arg.chars().nth(1).unwrap_or('-');
            format!("unknown shorthand flag: '{c}' in {arg}")
        }
        ErrorKind::UnknownArgument => {
            format!("unknown command \"{arg}\" for \"{}\"", path.join(" "))
        }
        ErrorKind::InvalidSubcommand => {
            let word = context(err, ContextKind::InvalidSubcommand).unwrap_or_default();
            format!(
                "unknown command \"{word}\" for \"{}\"\nRun '{} --help' for usage.",
                path.join(" "),
                path.join(" ")
            )
        }
        ErrorKind::InvalidValue | ErrorKind::ValueValidation => {
            match context(err, ContextKind::InvalidValue) {
                Some(value) if !value.is_empty() || arg.contains('[') => {
                    let why = super::flags::go_bool(&value).err().unwrap_or_default();
                    format!(
                        "invalid argument \"{value}\" for \"{}\" flag: {why}",
                        flag_name(&arg)
                    )
                }
                _ => format!("flag needs an argument: {}", typed_form(args, &arg, root)),
            }
        }
        _ => err.to_string().trim_end().to_string(),
    }
}
