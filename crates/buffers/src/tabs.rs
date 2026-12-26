//! Aligned columns, as Go's text/tabwriter lays them out.

/// Lays out rows the way a `tabwriter` with padding 2 and a space pad does.
///
/// Every cell but the last of a row is tab-terminated and padded to the widest
/// cell of its column plus two; the last cell is never padded, so an empty last
/// cell leaves the row ending after the padding of the one before it. Widths
/// count characters, as the Go writer counts runes. A row without cells is an
/// empty line.
pub fn render(rows: &[Vec<String>]) -> String {
    let mut widths: Vec<usize> = Vec::new();
    for row in rows {
        for (j, cell) in row.iter().enumerate().take(row.len().saturating_sub(1)) {
            if widths.len() <= j {
                widths.resize(j + 1, 0);
            }
            widths[j] = widths[j].max(cell.chars().count() + 2);
        }
    }
    let mut out = String::new();
    for row in rows {
        for (j, cell) in row.iter().enumerate() {
            out.push_str(cell);
            if j + 1 < row.len() {
                out.push_str(&" ".repeat(widths[j] - cell.chars().count()));
            }
        }
        out.push('\n');
    }
    out
}

/// Builds a row from string slices.
pub fn row(cells: &[&str]) -> Vec<String> {
    cells.iter().map(|c| (*c).to_string()).collect()
}
