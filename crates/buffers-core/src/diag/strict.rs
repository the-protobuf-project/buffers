//! The severity policy: the `strict=` parameter.

use super::quote::go_quote;
use super::{ALL_RULES, Diagnostic, Rule};
use std::collections::HashMap;

/// What the caller decided a rule means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    /// Report the problem and continue.
    Warn,
    /// Fail the build.
    Error,
}

/// Resolves a rule to a severity.
#[derive(Clone, Debug)]
pub struct Strictness {
    /// Applies to any rule the spec did not name.
    default: Severity,
    /// The severities the spec named.
    by_rule: HashMap<Rule, Severity>,
}

impl Strictness {
    /// The severity for a rule.
    pub fn of(&self, rule: Rule) -> Severity {
        self.by_rule.get(&rule).copied().unwrap_or(self.default)
    }

    /// Splits diagnostics into the ones that fail the build and the ones that
    /// only report, keeping their order.
    pub fn partition(&self, diags: Vec<Diagnostic>) -> (Vec<Diagnostic>, Vec<Diagnostic>) {
        diags
            .into_iter()
            .partition(|d| self.of(d.rule) == Severity::Error)
    }
}

/// The valid rule names, sorted and joined by `, `.
pub fn rule_list() -> String {
    let mut names: Vec<&str> = ALL_RULES.iter().map(|r| r.name()).collect();
    names.sort_unstable();
    names.join(", ")
}

/// Go's strings.TrimSpace for the ASCII and Unicode white space it trims.
fn trim(s: &str) -> &str {
    s.trim_matches(char::is_whitespace)
}

/// Reads the severity spec: `""` warns on every rule, `"true"` makes every rule an
/// error, `"ordinal:error,lint:warn"` sets rules one by one. An unknown rule, a
/// rule set twice and a bad severity are errors; the texts are Go's.
pub fn parse_strict(spec: &str) -> Result<Strictness, String> {
    let mut s = Strictness {
        default: Severity::Warn,
        by_rule: HashMap::new(),
    };
    match trim(spec) {
        "" | "false" => return Ok(s),
        "true" => {
            s.default = Severity::Error;
            return Ok(s);
        }
        _ => {}
    }
    for part in trim(spec).split(',') {
        let part = trim(part);
        if part.is_empty() {
            continue;
        }
        let Some((name, level)) = part.split_once(':') else {
            return Err(format!(
                "strict: {} is not \"rule:severity\" (valid rules: {})",
                go_quote(part),
                rule_list()
            ));
        };
        let name = trim(name);
        let Some(rule) = Rule::from_name(name) else {
            return Err(format!(
                "strict: unknown rule {} (valid rules: {})",
                go_quote(name),
                rule_list()
            ));
        };
        if s.by_rule.contains_key(&rule) {
            return Err(format!(
                "strict: rule {} is set more than once",
                go_quote(name)
            ));
        }
        let sev = match trim(level) {
            "error" => Severity::Error,
            "warn" => Severity::Warn,
            _ => {
                return Err(format!(
                    "strict: {} is not a severity for rule {} (valid: error, warn)",
                    go_quote(level),
                    go_quote(name)
                ));
            }
        };
        s.by_rule.insert(rule, sev);
    }
    Ok(s)
}
