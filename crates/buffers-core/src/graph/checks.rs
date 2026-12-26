//! The checks that run once over the finished graph. They need the whole
//! graph: a package split across two ROS packages cannot be seen from any
//! single file.

use super::File;
use super::builder::Builder;
use crate::diag::{Diagnostic, Rule};
use crate::ledger::or_default;
use std::collections::BTreeMap;

impl Builder<'_> {
    /// Reports one proto package whose files disagree about which ROS package
    /// they belong to.
    ///
    /// It is legal, as the ROS target emits the types into two package
    /// directories and references them across the boundary, and it is almost
    /// always an oversight: `ros_package` is set per file, and forgetting it on
    /// one file of a package silently defaults that file to the proto package
    /// name. The result compiles and splits an enum away from the messages that
    /// use it.
    pub(super) fn check_ros_packages(&mut self, files: &[File]) {
        let mut by_proto: BTreeMap<&str, BTreeMap<&str, Vec<&str>>> = BTreeMap::new();
        for f in files {
            by_proto
                .entry(&f.package)
                .or_default()
                .entry(&f.ros_package)
                .or_default()
                .push(&f.path);
        }
        for (pkg, groups) in by_proto {
            if groups.len() < 2 {
                continue;
            }
            let mut names: Vec<String> = groups
                .into_iter()
                .map(|(ros, mut paths)| {
                    paths.sort_unstable();
                    format!("{ros} ({})", paths.join(", "))
                })
                .collect();
            names.sort_unstable();
            let what = or_default(&self.vocab.file_ros_package, "ROS package option");
            self.report(Diagnostic {
                rule: Rule::Lint,
                node: pkg.to_string(),
                message: format!(
                    "proto package {pkg} is split across {} ROS packages: {}",
                    names.len(),
                    names.join("; ")
                ),
                hint: format!(
                    "set the same {what} on every file of the package — the default is derived per file, so omitting it on one file splits that file's types out"
                ),
            });
        }
    }
}
