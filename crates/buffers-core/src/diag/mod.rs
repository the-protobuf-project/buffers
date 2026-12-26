//! Recoverable problems, the severity policy and how they are shown.
//!
//! Port of `diag.go` and `diag_build.go` of protokit's buffers package.

mod quote;
mod sort;
mod strict;

pub use quote::go_quote;
pub use sort::{join_diags, sort_diags};
pub use strict::{Severity, Strictness, parse_strict, rule_list};

use std::fmt;

/// Names a class of recoverable problem. The set is closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Rule {
    /// Slots: an unreserved gap, a pin that disagrees with the ledger, and so on.
    Ordinal,
    /// A message that asked for a packed layout and does not qualify.
    Layout,
    /// A construct a specific target cannot express.
    Target,
    /// Everything advisory.
    Lint,
}

/// Every rule, in the order Go declares them.
pub const ALL_RULES: [Rule; 4] = [Rule::Ordinal, Rule::Layout, Rule::Target, Rule::Lint];

impl Rule {
    /// The rule's name as written in a `strict=` spec and in a diagnostic.
    pub fn name(self) -> &'static str {
        match self {
            Rule::Ordinal => "ordinal",
            Rule::Layout => "layout",
            Rule::Target => "target",
            Rule::Lint => "lint",
        }
    }

    /// The rule with this name, or None when the name is not in the closed set.
    pub fn from_name(name: &str) -> Option<Rule> {
        ALL_RULES.into_iter().find(|r| r.name() == name)
    }
}

impl fmt::Display for Rule {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// One recoverable problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// The class of problem, which decides the severity applied to it.
    pub rule: Rule,
    /// What the problem is about: a full proto name.
    pub node: String,
    /// The problem, phrased as what is wrong.
    pub message: String,
    /// The fix, when there is a specific one; empty when there is none.
    pub hint: String,
}

impl fmt::Display for Diagnostic {
    /// Renders `RULE: NODE: MSG`, then `\n    fix: HINT` when there is a hint.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}: {}", self.rule, self.node, self.message)?;
        if !self.hint.is_empty() {
            write!(f, "\n    fix: {}", self.hint)?;
        }
        Ok(())
    }
}

impl Diagnostic {
    /// Renders the diagnostic as a plugin prints it: `warning: ` before the text.
    pub fn render_warning(&self) -> String {
        format!("warning: {self}")
    }
}
