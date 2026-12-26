//! Casing conversions for the target formats, ported from Go `names`.

/// Joins underscore-separated words, capitalizing each word's initial; the
/// first emitted word follows `upper_first`. "First" means the first word that
/// is not empty, so `_value` in lower camel case is `value`.
///
/// Go cuts the first byte of a word. A word that starts with a non-ASCII
/// character is kept as it is here, because Go's result is not valid UTF-8.
fn convert(s: &str, upper_first: bool) -> String {
    let mut out = String::new();
    let mut first = true;
    for part in s.split('_').filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(c) = chars.next() {
            let c = if first && !upper_first {
                c.to_ascii_lowercase()
            } else {
                c.to_ascii_uppercase()
            };
            out.push(c);
            out.push_str(chars.as_str());
        }
        first = false;
    }
    out
}

/// Upper-camel-cases a snake_case name: `point_cloud` is `PointCloud`. Interior
/// capitals stay, so `IMU` stays `IMU`.
pub fn pascal(s: &str) -> String {
    convert(s, true)
}

/// Lower-camel-cases a snake_case name: `display_name` is `displayName`. The
/// result never starts with a capital, as Cap'n Proto requires.
pub fn camel(s: &str) -> String {
    convert(s, false)
}

/// Converts a PascalCase name to SCREAMING_SNAKE. A word starts after a
/// lowercase letter or digit, and at the last capital of a run of capitals when
/// a lowercase letter follows: `IMUReading` is `IMU_READING`, `IMU` is `IMU`.
pub fn screaming_snake(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if i > 0 && c.is_ascii_uppercase() {
            let prev = chars[i - 1];
            let next_lower = chars.get(i + 1).is_some_and(char::is_ascii_lowercase);
            if !prev.is_ascii_uppercase() || next_lower {
                out.push('_');
            }
        }
        out.push(c);
    }
    out.chars().map(simple_upper).collect()
}

/// Upper-cases one character the way Go's `unicode.ToUpper` does: a character
/// whose upper case is more than one character stays as it is.
fn simple_upper(c: char) -> char {
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}
