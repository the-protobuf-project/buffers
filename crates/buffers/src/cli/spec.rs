//! The command tree: every command, flag, short form and description.

use super::flags::go_bool;
use super::shells;
use super::texts::*;
use clap::{Arg, ArgAction, Command};

/// The help of a command that takes flags: description, usage, flags.
pub(super) const LEAF: &str = "{about-with-newline}\n{usage-heading}\n  {usage}\n\n{all-args}";

/// The help of a command that lists commands, then closes with a pointer.
pub(super) const GROUP: &str =
    "{about-with-newline}\n{usage-heading}\n  {usage}\n\n{all-args}{after-help}";

/// The line that closes the help of a command with subcommands.
pub(super) fn pointer(path: &str) -> String {
    format!("Use \"{path} [command] --help\" for more information about a command.")
}

/// A command with the shared settings: no clap help or version, source layout.
pub(super) fn base(
    name: &'static str,
    short: &'static str,
    usage: &'static str,
    template: &'static str,
) -> Command {
    Command::new(name)
        .about(short)
        .override_usage(usage)
        .disable_help_flag(true)
        .disable_version_flag(true)
        .disable_help_subcommand(true)
        .term_width(0)
        .help_template(template)
        .subcommand_help_heading("Available Commands")
        .next_help_heading("Flags")
}

/// The `-h, --help` flag of a command.
pub(super) fn help_flag(name: &str) -> Arg {
    Arg::new("help")
        .short('h')
        .long("help")
        .action(ArgAction::SetTrue)
        .help(format!("help for {name}"))
}

/// A boolean flag that takes an optional `=VALUE`, read as Go reads it.
fn bool_flag(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .num_args(0..=1)
        .require_equals(true)
        .default_missing_value("true")
        .default_value("false")
        .hide_default_value(true)
        .value_name("bool")
        .value_parser(go_bool)
        .overrides_with(name)
        .help(help)
}

/// A flag that takes one value, which may start with a dash; the last one wins.
fn string_flag(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(name)
        .value_name("string")
        .allow_hyphen_values(true)
        .overrides_with(name)
        .help(help)
}

/// The words after the command that Go ignores.
fn extra_args() -> Arg {
    Arg::new("rest").num_args(0..).hide(true)
}

/// A command that takes flags and ignores stray words.
fn leaf(
    name: &'static str,
    short: &'static str,
    usage: &'static str,
    long: Option<&'static str>,
) -> Command {
    let cmd = base(name, short, usage, LEAF).arg(extra_args());
    match long {
        Some(text) => cmd.long_about(text),
        None => cmd,
    }
}

/// The whole command tree, subcommands in the order cobra lists them.
pub fn root() -> Command {
    let doctor = leaf(
        "doctor",
        "Check which schema compilers are installed, and print how to get the rest",
        "buffers doctor [flags]",
        Some(DOCTOR_LONG),
    )
    .arg(help_flag("doctor"))
    .arg(bool_flag(
        "strict",
        "exit non-zero when anything is missing, for a CI preflight",
    ));
    let generate = leaf(
        "generate",
        "Render every configured target from the protos",
        "buffers generate [flags]",
        Some(GENERATE_LONG),
    )
    .arg(string_flag("config", "path to buffers.yaml (default \"buffers.yaml\")").short('c'))
    .arg(bool_flag(
        "dry-run",
        "report what would be written without writing it",
    ))
    .arg(help_flag("generate"))
    .arg(string_flag(
        "lang",
        "also compile the emitted schema into this language, overriding the config's languages",
    ))
    .arg(
        Arg::new("target")
            .short('t')
            .long("target")
            .value_name("strings")
            .action(ArgAction::Append)
            .allow_hyphen_values(true)
            .help("render only these targets (default: every entry in the config)"),
    );
    let help = base(
        "help",
        "Help about any command",
        "buffers help [command] [flags]",
        LEAF,
    )
    .long_about(
        "Help provides help for any command in the application.\nSimply type buffers help [path to command] for full details.",
    )
    .arg(Arg::new("topic").num_args(0..).hide(true))
    .arg(help_flag("help"));
    let init = leaf(
        "init",
        "Write a starter buffers.yaml",
        "buffers init [flags]",
        None,
    )
    .arg(bool_flag("force", "overwrite an existing config"))
    .arg(help_flag("init"));
    let targets = leaf(
        "targets",
        "List the targets, their languages, and which toolchains are installed",
        "buffers targets [flags]",
        None,
    )
    .arg(help_flag("targets"));
    let verify = leaf(
        "verify",
        "Fail if regenerating would move a field's target slot",
        "buffers verify [flags]",
        Some(VERIFY_LONG),
    )
    .arg(string_flag("config", "path to buffers.yaml (default \"buffers.yaml\")").short('c'))
    .arg(help_flag("verify"));
    base(
        "buffers",
        "One AIP-annotated schema, every serialization surface",
        "buffers [command]",
        GROUP,
    )
    .long_about(ROOT_LONG)
    .after_help(pointer("buffers"))
    .arg(help_flag("buffers"))
    .arg(
        Arg::new("version")
            .short('v')
            .long("version")
            .action(ArgAction::SetTrue)
            .help("version for buffers"),
    )
    .subcommands([
        shells::completion(),
        doctor,
        generate,
        help,
        init,
        targets,
        verify,
    ])
}
