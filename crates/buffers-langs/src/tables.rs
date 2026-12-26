//! Lookups over the static tables that stand in for Go's map literals.

/// Finds a key in a table of pairs.
pub(crate) fn get<T: Copy>(table: &[(&str, T)], key: &str) -> Option<T> {
    table.iter().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

/// Reports whether a table has a key.
#[cfg(test)]
pub(crate) fn has<T>(table: &[(&str, T)], key: &str) -> bool {
    table.iter().any(|(k, _)| *k == key)
}

/// Renders a table's keys sorted, for an error listing what is supported.
pub(crate) fn keys(table: &[(&str, &str)]) -> String {
    let mut out: Vec<&str> = table.iter().map(|(k, _)| *k).collect();
    out.sort_unstable();
    out.join(", ")
}
