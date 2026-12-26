//! The stable order diagnostics are reported in, and the joined form.

use super::Diagnostic;

/// Sorts by node, then by message. The sort is stable, like Go's SliceStable.
pub fn sort_diags(diags: &mut [Diagnostic]) {
    diags.sort_by(|a, b| a.node.cmp(&b.node).then_with(|| a.message.cmp(&b.message)));
}

/// Renders diagnostics as an indented list for one error: the texts joined by
/// `\n  - `.
pub fn join_diags(diags: &[Diagnostic]) -> String {
    let texts: Vec<String> = diags.iter().map(ToString::to_string).collect();
    texts.join("\n  - ")
}
