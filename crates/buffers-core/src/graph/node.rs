//! The target allow-list every node of the graph can carry, and the small
//! normalisations the walk applies to what the annotation reader returns.

/// Whether a target allow-list admits the given target. An empty list admits
/// everything, and so does an empty target, which is what a caller filtering
/// on skip alone passes.
pub fn allows(list: &[String], target: &str) -> bool {
    list.is_empty() || target.is_empty() || list.iter().any(|t| t == target)
}

/// Clamps a bound to zero: the bounds are int32 because AIP-141 forbids
/// unsigned types in an API surface, so a negative value means nothing.
pub(crate) fn non_negative(n: i32) -> u32 {
    u32::try_from(n).unwrap_or(0)
}
