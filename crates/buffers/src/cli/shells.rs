//! The `completion` command and the shells it writes scripts for.

use super::spec::{GROUP, LEAF, base, help_flag, pointer};
use super::texts::{BASH_LONG, COMPLETION_LONG, FISH_LONG, POWERSHELL_LONG, ZSH_LONG};
use clap::{Arg, ArgAction, Command};

/// One shell of `completion`.
fn shell(name: &'static str, long: &'static str, usage: &'static str) -> Command {
    let short: &'static str = match name {
        "bash" => "Generate the autocompletion script for bash",
        "zsh" => "Generate the autocompletion script for zsh",
        "fish" => "Generate the autocompletion script for fish",
        _ => "Generate the autocompletion script for powershell",
    };
    base(name, short, usage, LEAF)
        .long_about(long)
        .arg(help_flag(name))
        .arg(
            Arg::new("no-descriptions")
                .long("no-descriptions")
                .action(ArgAction::SetTrue)
                .help("disable completion descriptions"),
        )
}

/// The `completion` command with one subcommand per shell.
pub(super) fn completion() -> Command {
    base(
        "completion",
        "Generate the autocompletion script for the specified shell",
        "buffers completion [command]",
        GROUP,
    )
    .long_about(COMPLETION_LONG)
    .after_help(pointer("buffers completion"))
    .allow_external_subcommands(true)
    .arg(help_flag("completion"))
    .subcommand(shell("bash", BASH_LONG, "buffers completion bash"))
    .subcommand(shell("fish", FISH_LONG, "buffers completion fish [flags]"))
    .subcommand(shell(
        "powershell",
        POWERSHELL_LONG,
        "buffers completion powershell [flags]",
    ))
    .subcommand(shell("zsh", ZSH_LONG, "buffers completion zsh [flags]"))
}
