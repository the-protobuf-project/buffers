//! Keeping the slots of files a run was not given.
//!
//! A plugin run sees the files of its request and no others: under buf's default
//! strategy, those of one directory. The ledger it writes must still hold what
//! the other runs recorded, or their slots are lost and a later run may number
//! those fields differently.

use super::lock::Lock;
use std::collections::BTreeSet;

/// Decides which recorded nodes belong to the packages a run generates.
struct Owned<'a> {
    /// The packages of the files the run generates.
    packages: &'a BTreeSet<String>,
    /// The full names of every message known, now or in the old ledger.
    messages: BTreeSet<&'a str>,
}

impl Owned<'_> {
    /// Whether the run speaks for `node`: it is declared at the top of one of
    /// the packages, or inside a message that is. `a.v1.M` is not of package
    /// `a` unless `a.v1` is a message.
    fn has(&self, node: &str) -> bool {
        self.packages.iter().any(|package| {
            let rest = if package.is_empty() {
                node
            } else {
                match node
                    .strip_prefix(package.as_str())
                    .and_then(|r| r.strip_prefix('.'))
                {
                    Some(rest) => rest,
                    None => return false,
                }
            };
            match rest.find('.') {
                None => true,
                Some(dot) => {
                    let top = &node[..node.len() - rest.len() + dot];
                    self.messages.contains(top)
                }
            }
        })
    }
}

/// Adds to `new` the nodes of `old` that the run did not speak for: those
/// outside `packages`, the packages of the files it generates. A node of these
/// packages that is no longer there was deleted, and stays out. `known` names
/// the messages of the run, recorded or not.
pub fn keep_unseen<'a>(
    mut new: Lock,
    old: &'a Lock,
    packages: &'a BTreeSet<String>,
    known: impl Iterator<Item = &'a str>,
) -> Lock {
    let owned = Owned {
        packages,
        messages: known
            .chain(old.messages.iter().map(|m| m.node.as_str()))
            .collect(),
    };
    let (messages, enums, services) = (new.messages.len(), new.enums.len(), new.services.len());
    new.messages
        .extend(old.messages.iter().filter(|m| !owned.has(&m.node)).cloned());
    new.enums
        .extend(old.enums.iter().filter(|e| !owned.has(&e.node)).cloned());
    new.services
        .extend(old.services.iter().filter(|s| !owned.has(&s.node)).cloned());
    if (new.messages.len(), new.enums.len(), new.services.len()) == (messages, enums, services) {
        return new;
    }
    new.messages.sort_by(|a, b| a.node.cmp(&b.node));
    new.enums.sort_by(|a, b| a.node.cmp(&b.node));
    new.services.sort_by(|a, b| a.node.cmp(&b.node));
    new.reindex();
    new
}
