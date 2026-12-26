//! Parses the command line, dispatches it and maps failures to exit codes.

mod csv;
mod errors;
mod flags;
mod help;
mod route;
mod shells;
mod spec;
mod texts;

use crate::cmd;
use crate::config::FILE_NAME;
use crate::pipeline::Pipeline;
use clap::ArgMatches;
use std::io::Write;

/// The build version; a release build sets `BUFFERS_VERSION`.
pub const VERSION: &str = match option_env!("BUFFERS_VERSION") {
    Some(v) => v,
    None => "dev",
};

/// Runs the command line `args` (without the program name) and returns the exit
/// code: 0 on success, 1 on any failure, as cobra's `Execute` did. Output goes to
/// `out`, and `Error: ` lines to `err`.
pub fn run<P: Pipeline>(
    args: &[String],
    pipeline: &P,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let root = spec::root();
    let result = route::route(&root, args).and_then(|routed| {
        let argv = std::iter::once("buffers".to_string()).chain(routed.iter().cloned());
        match root.clone().try_get_matches_from(argv) {
            Ok(matches) => dispatch(&root, &matches, pipeline, out, err),
            Err(e) => Err(errors::describe(&e, &routed, &root)),
        }
    });
    match result {
        Ok(()) => 0,
        Err(message) => {
            let _ = writeln!(err, "Error: {message}");
            1
        }
    }
}

/// The string values of a flag, in the order given.
fn many(m: &ArgMatches, id: &str) -> Vec<String> {
    m.get_many::<String>(id)
        .map(|v| v.cloned().collect())
        .unwrap_or_default()
}

/// The value of a string flag, or the default.
fn one(m: &ArgMatches, id: &str, default: &str) -> String {
    m.get_one::<String>(id)
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

/// A boolean flag read with Go's rules; absent means false.
fn on(m: &ArgMatches, id: &str) -> bool {
    m.get_one::<bool>(id).copied().unwrap_or(false)
}

/// Prints the help of the command at `path`.
fn show(root: &clap::Command, path: &[&str], out: &mut dyn Write) -> Result<(), String> {
    let _ = write!(out, "{}", help::render(root, path));
    Ok(())
}

/// Routes parsed arguments to a command.
fn dispatch<P: Pipeline>(
    root: &clap::Command,
    m: &ArgMatches,
    pipeline: &P,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    if m.get_flag("help") {
        return show(root, &[], out);
    }
    if m.get_flag("version") {
        let _ = writeln!(out, "buffers version {VERSION}");
        return Ok(());
    }
    let Some((name, sub)) = m.subcommand() else {
        return show(root, &[], out);
    };
    // pflag reads every flag before a command looks at any of them.
    let targets = match name {
        "generate" => flags::csv_values(&many(sub, "target"), "-t, --target")?,
        _ => Vec::new(),
    };
    if name != "completion" && name != "help" && sub.get_flag("help") {
        return show(root, &[name], out);
    }
    match name {
        "init" => cmd::init::run(on(sub, "force"), out),
        "targets" => cmd::targets::run(out),
        "doctor" => cmd::doctor::run(on(sub, "strict"), out),
        "verify" => cmd::verify::run(pipeline, &one(sub, "config", FILE_NAME), out, err),
        "generate" => {
            let args = cmd::generate::Args {
                config: one(sub, "config", FILE_NAME),
                targets,
                lang: one(sub, "lang", ""),
                dry_run: on(sub, "dry-run"),
            };
            cmd::generate::run(pipeline, &args, out, err)
        }
        "help" => help_command(root, sub, out, err),
        _ => completion(root, sub, out),
    }
}

/// `buffers help [command]`.
fn help_command(
    root: &clap::Command,
    sub: &ArgMatches,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<(), String> {
    if sub.get_flag("help") {
        return show(root, &["help"], out);
    }
    let words = many(sub, "topic");
    match help::topic(root, &words) {
        Some(path) => show(root, &path, out),
        None => {
            let _ = write!(err, "{}", help::unknown_topic(root, &words));
            Ok(())
        }
    }
}

/// `buffers completion [shell]`: a script for a shell, or the help of the group.
fn completion(root: &clap::Command, m: &ArgMatches, out: &mut dyn Write) -> Result<(), String> {
    use clap_complete::Shell;
    let shell = match m.subcommand() {
        Some(("bash", s)) => Some(("bash", Shell::Bash, s)),
        Some(("zsh", s)) => Some(("zsh", Shell::Zsh, s)),
        Some(("fish", s)) => Some(("fish", Shell::Fish, s)),
        Some(("powershell", s)) => Some(("powershell", Shell::PowerShell, s)),
        _ => None,
    };
    let Some((name, shell, sub)) = shell else {
        return show(root, &["completion"], out);
    };
    if sub.get_flag("help") {
        return show(root, &["completion", name], out);
    }
    clap_complete::generate(shell, &mut root.clone(), "buffers", out);
    Ok(())
}
