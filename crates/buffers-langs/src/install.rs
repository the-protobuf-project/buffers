//! Turns "that compiler is not on PATH" into the one line this machine can
//! paste.
//!
//! The useful answer differs by operating system, by the package manager actually
//! installed, and by compiler. Recipes are declared per manager, the manager is
//! detected by looking for its binary, and the one command that will work here is
//! printed. When nothing matches, the upstream install page is printed instead:
//! a worse answer and an accurate one.

use crate::fsx::look_path;
use crate::tables::get;
use crate::tools::tools;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// How to obtain one compiler.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Install {
    /// Maps a package manager to the command that installs the compiler there. A
    /// manager absent from the map has no recipe and falls back to `docs`.
    pub by: BTreeMap<String, String>,
    /// The upstream install page, printed when no recipe matches this machine.
    pub docs: String,
    /// Extra lines shown alongside whichever recipe is chosen.
    pub notes: Vec<String>,
}

/// The package managers worth trying, per operating system, in order of
/// preference. brew is last on linux: whoever has it usually also has the
/// distribution's own manager. zypper is absent on purpose: a detected manager
/// with no recipe is worse than not detecting it.
pub(crate) const MANAGERS: &[(&str, &[&str])] = &[
    ("darwin", &["brew", "port"]),
    ("linux", &["apt", "dnf", "pacman", "apk", "brew"]),
];

/// The executable whose presence proves a manager; apt is looked up as apt-get.
pub(crate) const MANAGER_BINARIES: &[(&str, &str)] = &[
    ("apt", "apt-get"),
    ("dnf", "dnf"),
    ("pacman", "pacman"),
    ("apk", "apk"),
    ("brew", "brew"),
    ("port", "port"),
];

/// Reports the package manager to give instructions for on this machine, or ""
/// when none is recognized. The detection runs once.
pub fn manager() -> &'static str {
    static MANAGER: OnceLock<String> = OnceLock::new();
    MANAGER.get_or_init(|| {
        let os = if std::env::consts::OS == "macos" {
            "darwin"
        } else {
            std::env::consts::OS
        };
        for (goos, list) in MANAGERS {
            if *goos != os {
                continue;
            }
            for name in *list {
                if get(MANAGER_BINARIES, name).is_some_and(|bin| look_path(bin).is_some()) {
                    return (*name).to_string();
                }
            }
        }
        String::new()
    })
}

impl Install {
    /// Returns the single instruction to show on this machine: one line, not a
    /// menu, because the next thing that should happen is a paste.
    pub fn line(&self) -> String {
        match self.by.get(manager()) {
            Some(cmd) => cmd.clone(),
            None => format!("see {}", self.docs),
        }
    }

    /// Returns the instruction with any notes beneath it, indented for an error
    /// message.
    pub fn detail(&self, indent: &str) -> String {
        let pad = format!("{indent}{}", " ".repeat("install: ".len()));
        let mut lines = vec![format!("{indent}install: {}", self.line())];
        for note in &self.notes {
            lines.push(format!("{pad}{note}"));
        }
        if manager().is_empty() && !self.by.is_empty() {
            lines.push(format!(
                "{pad}no package manager recognized here; the recipes this build knows:"
            ));
            lines.extend(self.recipes(&format!("{pad}  ")));
        }
        lines.join("\n")
    }

    /// Lists every known command, one per line and aligned, for the case where
    /// none applies and the reader has to pick or translate one.
    fn recipes(&self, indent: &str) -> Vec<String> {
        let width = self.by.keys().map(String::len).max().unwrap_or(0);
        self.by
            .iter()
            .map(|(name, cmd)| format!("{indent}{name:<width$}  {cmd}"))
            .collect()
    }
}

/// Returns the install recipe for a target's compiler, if the target has one.
pub fn install_for(target: &str) -> Option<Install> {
    tools().get(target).map(|t| t.install.clone())
}
