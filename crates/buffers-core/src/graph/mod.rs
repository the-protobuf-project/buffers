//! The message graph built from kiln's IR: files, messages, fields, enums and
//! services, with every field pinned to a stable target slot.
//!
//! Port of protokit's `buffers` package: `Build` and its passes. The graph is
//! built from the API graph that kiln attaches to the request (`Gen::ir`), in
//! the order of the request's files. It is a graph of plain values: a reference
//! to another node is its full proto name, resolved through [`Schema`].
//!
//! The passes, in order: every file's types, so a later pass can resolve a
//! reference to anything the request knows; the slots of every generated
//! message and enum; the layouts, which need the fields to exist; then the
//! services of the generated files and the imports each of them needs.

mod builder;
mod checks;
mod enums;
mod helpers;
mod input;
mod kind;
mod layout;
mod message;
mod model;
mod node;
mod oneof_gap;
mod service;
mod slots;
mod walk_enum;
mod walk_field;
mod walk_file;
mod walk_map;
mod walk_message;
mod walk_service;
mod width;
mod wire;
mod wk;

pub use enums::{Enum, EnumValue};
pub use helpers::{doc_of, format_of, go_package, java_package};
pub use kind::Kind;
pub use message::{Field, Message, Oneof};
pub use model::{Dependency, File, Schema};
pub use node::allows;
pub use service::{Method, Service};
pub use walk_map::entry_name;
pub use walk_service::classify_method;
pub use width::IntWidthExt;
pub use wk::{is_null_value, wrapped_kind, wrapper_kind};

use crate::diag::{join_diags, parse_strict, sort_diags};
use crate::ledger::load_lock;
use builder::{Builder, Cx};
use input::Input;
use kiln_abi::plugin::Gen;
use oneof_gap::OneofGap;
use std::collections::BTreeMap;

/// Configures a build.
#[derive(Clone, Debug, Default)]
pub struct Options {
    /// The per-rule severity spec, spelled as the `strict=` parameter.
    pub strict: String,
    /// Where the ordinal ledger is read from. Empty starts from an empty
    /// ledger, which is what a test or a first run wants.
    pub lock_path: String,
}

/// Builds the graph of a plugin run.
///
/// Every file contributes its types to the indexes, imported ones included: a
/// generated message may have a field whose type is declared in a dependency,
/// and a target that cannot resolve it cannot emit an include for it. Only the
/// generate-flagged files become `Schema::files`, though. An error is the
/// text of the first thing that stopped the build, or the schema problems that
/// the strictness turns into errors.
pub fn build(g: &Gen, opts: &Options) -> Result<Schema, String> {
    let input = Input::of(g)?;
    build_from(&input, opts)
}

/// The passes of [`build`], over what it read.
fn build_from(input: &Input<'_>, opts: &Options) -> Result<Schema, String> {
    let strict = parse_strict(&opts.strict)?;
    let lock = load_lock(&opts.lock_path)?;
    let gap: &OneofGap = &input.gap;
    let mut b = Builder::new(lock, gap);
    b.generated = input
        .files
        .iter()
        .filter(|(_, g)| *g)
        .map(|(f, _)| f.node.name.clone())
        .collect();

    // Pass 1: every file's types, so that later passes can resolve a reference
    // to anything the request knows about.
    let mut files = Vec::new();
    for (f, generate) in &input.files {
        let mut file = b.file(f, *generate)?;
        let cx = Cx {
            path: &file.path,
            package: &file.package,
            syntax: &f.syntax,
            generate: *generate,
        };
        let (mut messages, mut enums) = (Vec::new(), Vec::new());
        for m in &f.messages {
            messages.push(b.message(m, &cx)?);
        }
        for e in &f.enums {
            enums.push(b.enum_(e, &cx)?);
        }
        (file.messages, file.enums) = (messages, enums);
        files.push((file, *f));
    }

    // Pass 2: slots, over the whole index: an imported message's ordinals are
    // what a generated message's reference to it will be read through.
    let mut lock = b.assign_slots();

    // Pass 3: layout, after the fields exist, because a message is only packable
    // if every message it holds is packable, which needs the graph.
    b.resolve_layouts();

    // Pass 4: the services of the generated files, and the imports every
    // generated file turns out to need.
    let mut out: Vec<File> = Vec::new();
    let mut imported: BTreeMap<String, File> = BTreeMap::new();
    for (mut file, f) in files {
        if file.generate {
            let cx = Cx {
                path: &file.path,
                package: &file.package,
                syntax: &f.syntax,
                generate: true,
            };
            file.services = b.services(f, &cx)?;
            out.push(file);
        } else {
            imported.insert(file.path.clone(), file);
        }
    }
    let svc_lock = b.assign_method_slots(&mut out);
    lock.services = svc_lock.services;
    lock.reindex();
    let imports: Vec<Vec<String>> = out.iter().map(|f| b.resolve_imports(f)).collect();
    for (f, i) in out.iter_mut().zip(imports) {
        f.imports = i;
    }
    b.check_ros_packages(&out);

    let mut diags = std::mem::take(&mut b.pending);
    sort_diags(&mut diags);
    let (errs, _) = strict.partition(diags.clone());
    if !errs.is_empty() {
        return Err(format!(
            "{} schema problem(s):\n  - {}",
            errs.len(),
            join_diags(&errs)
        ));
    }
    Ok(Schema {
        files: out,
        imported,
        messages: b.messages,
        enums: b.enums,
        lock,
        diags,
    })
}
