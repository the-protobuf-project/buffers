//! The file names a program can have on disk: on Windows `flatc` is `flatc.exe`.

/// The extensions tried on Windows when `PATHEXT` is not set.
const DEFAULT_PATHEXT: &str = ".COM;.EXE;.BAT;.CMD";

/// The file names to try for the program `name`, in order. Everywhere but on
/// Windows that is the name itself; on Windows it is the name with each extension
/// of `PATHEXT`, and first as it stands when it has an extension already.
pub fn program_names(name: &str) -> Vec<String> {
    if !cfg!(windows) {
        return vec![name.to_string()];
    }
    let exts = std::env::var("PATHEXT").ok().filter(|v| !v.is_empty());
    with_extensions(name, exts.as_deref().unwrap_or(DEFAULT_PATHEXT))
}

/// Reports whether `name` says in which directory the program is, so that PATH is
/// not searched.
pub fn has_directory(name: &str) -> bool {
    name.contains('/') || (cfg!(windows) && name.contains('\\'))
}

/// `name` with each extension of `exts`, a list in the form of `PATHEXT`.
fn with_extensions(name: &str, exts: &str) -> Vec<String> {
    let last = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let own = last.contains('.').then(|| name.to_string());
    let added = exts
        .split(';')
        .filter(|e| !e.is_empty())
        .map(|e| format!("{name}{}", e.to_ascii_lowercase()));
    own.into_iter().chain(added).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bare_name_gets_each_extension() {
        assert_eq!(
            with_extensions("kiln", ".COM;.EXE;;"),
            ["kiln.com", "kiln.exe"]
        );
    }

    #[test]
    fn a_name_with_an_extension_is_tried_as_it_is_first() {
        assert_eq!(
            with_extensions("C:\\tools\\kiln.exe", ".EXE"),
            ["C:\\tools\\kiln.exe", "C:\\tools\\kiln.exe.exe"]
        );
    }

    #[test]
    fn a_dot_in_a_directory_is_no_extension() {
        assert_eq!(
            with_extensions("C:/v0.4.5/kiln", ".EXE"),
            ["C:/v0.4.5/kiln.exe"]
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn elsewhere_the_name_is_the_file_name() {
        assert_eq!(program_names("kiln"), ["kiln"]);
        assert!(!has_directory("a\\b"));
    }

    #[cfg(windows)]
    #[test]
    fn a_program_of_windows_is_found_by_its_bare_name() {
        assert!(crate::fsx::look_path("cmd").is_some());
        assert!(has_directory("a\\b"));
    }
}
