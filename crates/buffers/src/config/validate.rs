//! Checks a hand-edited config before a run writes anything, and resolves its
//! paths against the file it came from.
//!
//! Every problem is reported at once rather than the first.

use std::collections::HashSet;

use buffers_core::diag::go_quote as quote;

use super::gopath::join;
use super::{Config, ConfigError, VERSION};

impl Config {
    /// Reports every problem it finds at once, sorted.
    pub(crate) fn validate(&self, source: &str) -> Result<(), ConfigError> {
        let mut problems: Vec<String> = Vec::new();

        if self.version.trim().is_empty() {
            problems.push(format!(
                "version is required ({} is the only supported value)",
                quote(VERSION)
            ));
        } else if self.version != VERSION {
            problems.push(format!(
                "version {} is not supported by this build (expected {})",
                quote(&self.version),
                quote(VERSION)
            ));
        }

        let paths = !self.proto.paths.is_empty();
        let set = !self.proto.descriptor_set.is_empty();
        if !paths && !set {
            problems.push("proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)".into());
        }
        if paths && set {
            problems.push("proto sets both paths and descriptor_set; a descriptor set is already resolved, so paths would be ignored".into());
        }
        if self.generate.is_empty() {
            problems.push("generate is empty; name at least one target to render".into());
        }

        let mut seen: HashSet<&str> = HashSet::new();
        for (i, e) in self.generate.iter().enumerate() {
            if e.target.trim().is_empty() {
                problems.push(format!("generate[{i}].target is empty"));
                continue;
            }
            let out = e.out_dir();
            if seen.contains(out) {
                problems.push(format!(
                    "generate[{i}] writes to {}, which another entry already claims",
                    quote(out)
                ));
            }
            seen.insert(out);
        }

        if problems.is_empty() {
            return Ok(());
        }
        problems.sort();
        Err(ConfigError::Invalid {
            path: source.to_string(),
            problems,
        })
    }

    /// Rewrites every path to be relative to the config file's own directory.
    pub(crate) fn resolve(&mut self, base: &str) {
        if base.is_empty() || base == "." {
            return;
        }
        for p in self
            .proto
            .paths
            .iter_mut()
            .chain(self.proto.imports.iter_mut())
        {
            *p = join(&[base, p]);
        }
        if !self.proto.descriptor_set.is_empty() {
            self.proto.descriptor_set = join(&[base, &self.proto.descriptor_set]);
        }
        self.out = join(&[base, &self.out]);
        if !self.lock.is_empty() {
            self.lock = join(&[base, &self.lock]);
        }
    }
}
