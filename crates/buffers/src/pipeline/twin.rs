//! Two spellings of one proto in the files to generate, such as `a/b.proto`
//! and `./a/b.proto`.
//!
//! The old compiler took them for two files that declare the same symbols and
//! refused the run with its duplicate-symbol error. kiln sees one file, so a
//! copy of the proto is given to it under another name, and the error it then
//! gives is put in the words of the spellings.

use std::path::Path;

/// The name kiln gives the copy.
const COPY: &str = "buffers-twin-copy.proto";

/// The two spellings, and the names kiln knows the file by.
#[derive(Debug, Clone)]
pub(super) struct Twin {
    /// The spelling listed first, which the old compiler named as the file in error.
    first: String,
    /// The spelling listed second, which it named as the first definition.
    second: String,
    /// The name kiln gives the file itself.
    orig: String,
}

impl Twin {
    /// Notes the spellings; `orig` is the name kiln gives the file.
    pub(super) fn new(first: &str, second: &str, orig: &str) -> Twin {
        Twin {
            first: first.into(),
            second: second.into(),
            orig: orig.into(),
        }
    }

    /// Writes the copy of `disk` below `dir`. It returns the import root to
    /// give kiln and the path of the copy.
    pub(super) fn write_copy(dir: &Path, disk: &str) -> Result<(String, String), String> {
        let root = dir.join("twin");
        std::fs::create_dir_all(&root).map_err(|e| format!("create {}: {e}", root.display()))?;
        let at = root.join(COPY);
        std::fs::copy(disk, &at).map_err(|e| format!("copy {disk}: {e}"))?;
        Ok((
            root.to_string_lossy().into_owned(),
            at.to_string_lossy().into_owned(),
        ))
    }

    /// The length of the name of kiln's at the start of `rest`, if `rest` starts with
    /// one of the two names kiln knows the file by and a colon.
    fn names(&self, rest: &str) -> Option<usize> {
        [self.orig.as_str(), COPY]
            .iter()
            .find(|n| rest.starts_with(&format!("{n}:")))
            .map(|n| n.len())
    }

    /// Puts kiln's report in the words of the spellings: the file in error is
    /// the one listed first, and what it clashes with the one listed second.
    pub(super) fn respell(&self, said: &str) -> String {
        const DEFINED: &str = " already defined at ";
        said.split_inclusive('\n')
            .map(|line| {
                let at = line.find("--> ").map(|i| i + 4);
                if let Some((i, n)) = at.and_then(|i| Some((i, self.names(&line[i..])?))) {
                    return format!("{}{}{}", &line[..i], self.first, &line[i + n..]);
                }
                let at = line.find(DEFINED).map(|i| i + DEFINED.len());
                match at.and_then(|i| Some((i, self.names(&line[i..])?))) {
                    Some((i, n)) => format!("{}{}{}", &line[..i], self.second, &line[i + n..]),
                    None => line.to_string(),
                }
            })
            .collect()
    }
}
