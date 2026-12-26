//! The state one build accumulates, and the pass-ordering helpers every walk shares.

use super::oneof_gap::OneofGap;
use super::{Enum, Message};
use crate::diag::Diagnostic;
use crate::ledger::Lock;
use crate::options::{OptionError, Reader, Vocabulary, spellings};
use std::collections::{BTreeMap, HashMap, HashSet};

/// What a walk fails with: the text of the error of the build.
pub(super) type Res<T> = Result<T, String>;

/// Turns the error of an option that does not decode into that of the build.
pub(super) fn opt<T>(r: Result<T, OptionError>) -> Res<T> {
    r.map_err(|e| e.to_string())
}

/// What a walk needs to know of the file it is in.
pub(super) struct Cx<'a> {
    /// The path of the file.
    pub path: &'a str,
    /// The proto package.
    pub package: &'a str,
    /// The syntax of the file: `proto2`, `proto3` or `editions`.
    pub syntax: &'a str,
    /// Whether the request asked for this file's output.
    pub generate: bool,
}

/// The state one build accumulates.
pub(super) struct Builder<'a> {
    /// Reads the buffers.v1 vocabulary off the options of a node.
    pub anno: Reader,
    /// Spells that vocabulary's options in the hints of diagnostics.
    pub vocab: Vocabulary,
    /// The ledger this build read, consulted for every slot.
    pub lock: Lock,
    /// Every message seen, generated or imported.
    pub messages: BTreeMap<String, Message>,
    /// Every enum seen.
    pub enums: BTreeMap<String, Enum>,
    /// The proto path declaring each type, by full name.
    pub owner: HashMap<String, String>,
    /// The paths of the files to generate.
    pub generated: HashSet<String>,
    /// The diagnostics reported so far, in the order reported.
    pub pending: Vec<Diagnostic>,
    /// The options and comments of oneofs, which the IR lacks.
    pub gap: &'a OneofGap,
}

impl<'a> Builder<'a> {
    /// A builder over the given ledger, with the buffers.v1 vocabulary.
    pub(super) fn new(lock: Lock, gap: &'a OneofGap) -> Self {
        Builder {
            anno: Reader,
            vocab: spellings(),
            lock,
            messages: BTreeMap::new(),
            enums: BTreeMap::new(),
            owner: HashMap::new(),
            generated: HashSet::new(),
            pending: Vec::new(),
            gap,
        }
    }

    /// Records a diagnostic for the severity resolution at the end.
    pub(super) fn report(&mut self, d: Diagnostic) {
        self.pending.push(d);
    }

    /// Whether the file of the path is one to generate.
    pub(super) fn is_generated(&self, path: &str) -> bool {
        self.generated.contains(path)
    }
}
