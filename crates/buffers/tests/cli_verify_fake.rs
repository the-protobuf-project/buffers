//! `buffers verify` around a fake pipeline, the ledger diff and the warnings of
//! the compile step.

use buffers::cli::run;
use buffers::cmd::difflock::diff_locks;
use buffers::cmd::warnings::{
    warn_capnp_typescript, warn_old_flatc_for_go, warn_unreconcilable_jvm,
};
use buffers::config::{Config, Entry};
use buffers::pipeline::{FileMeta, Pipeline, RenderRequest, Sink};
use buffers_core::diag::Diagnostic;
use buffers_core::ledger::{Lock, MessageSlots, SlotEntry};
use buffers_langs::Group;

/// A pipeline whose build ends with a fixed ledger.
struct Rebuilt(Lock);

impl Pipeline for Rebuilt {
    type Model = ();
    fn build(&self, _cfg: &Config) -> Result<(), String> {
        Ok(())
    }
    fn render(
        &self,
        _c: &Config,
        _m: &(),
        _r: &RenderRequest<'_>,
        _s: &mut dyn Sink,
    ) -> Result<(), String> {
        Ok(())
    }
    fn lock(&self, _m: &()) -> Option<Lock> {
        Some(self.0.clone())
    }
    fn diagnostics(&self, _m: &()) -> Vec<Diagnostic> {
        Vec::new()
    }
    fn files(&self, _m: &()) -> Vec<FileMeta> {
        Vec::new()
    }
}

/// The slots of one message: (number, ordinal, name).
type Slots<'a> = &'a [(i32, i32, &'a str)];

/// A ledger of messages, each a node and its slots.
fn lock(messages: &[(&str, Slots<'_>)]) -> Lock {
    let messages = messages
        .iter()
        .map(|(node, fields)| MessageSlots {
            node: (*node).to_string(),
            fields: fields
                .iter()
                .map(|(number, ordinal, name)| SlotEntry {
                    number: *number,
                    ordinal: *ordinal,
                    name: (*name).to_string(),
                })
                .collect(),
        })
        .collect();
    Lock::from_parts(1, messages, Vec::new(), Vec::new())
}

/// Runs verify in a directory holding the committed ledger.
fn verify(committed: &Lock, rebuilt: Lock) -> (String, String, i32) {
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let config = dir.path().join("buffers.yaml");
    let body =
        "version: v1\nproto:\n  paths: [proto]\nlock: buffers.lock\ngenerate:\n  - target: capnp\n";
    if let Err(e) = std::fs::write(&config, body) {
        panic!("config: {e}");
    }
    if let Err(e) = std::fs::write(dir.path().join("buffers.lock"), committed.marshal()) {
        panic!("lock: {e}");
    }
    let args = [
        "verify".to_string(),
        "-c".to_string(),
        config.to_string_lossy().into_owned(),
    ];
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(&args, &Rebuilt(rebuilt), &mut out, &mut err);
    let at = |b: Vec<u8>| {
        String::from_utf8_lossy(&b).replace(&dir.path().to_string_lossy().to_string(), "@")
    };
    (at(out), at(err), code)
}

#[test]
fn an_unchanged_ledger_is_up_to_date() {
    let same = lock(&[("a.B", &[(1, 0, "x")])]);
    let (out, err, code) = verify(&same, same.clone());
    assert_eq!(
        (out.as_str(), err.as_str(), code),
        ("@/buffers.lock is up to date\n", "", 0)
    );
}

#[test]
fn a_moved_slot_is_a_wire_break() {
    let before = lock(&[("a.B", &[(1, 0, "x"), (2, 1, "y")])]);
    let after = lock(&[("a.B", &[(1, 0, "x"), (2, 2, "y")])]);
    let (out, err, code) = verify(&before, after);
    assert_eq!((out.as_str(), code), ("", 1));
    let want = "@/buffers.lock is out of date.\n\n  ! a.B.y MOVED from ordinal 1 to 2\n    ^ a.B: this is a WIRE BREAK. Every consumer compiled against the old schema now reads the wrong field. Add a `reserved` declaration for the removed number(s) and regenerate.\n\
\nRun `buffers generate` and commit the result.\nError: the ordinal ledger would change\n";
    assert_eq!(err, want);
}

#[test]
fn the_diff_orders_gone_added_moved_and_names_whole_messages() {
    let before = lock(&[
        ("a.Gone", &[(1, 0, "g")]),
        ("a.B", &[(1, 0, "x"), (3, 2, "z")]),
    ]);
    let after = lock(&[
        ("a.B", &[(1, 0, "x"), (4, 3, "w")]),
        ("a.New", &[(1, 0, "n")]),
    ]);
    let lines = diff_locks(&before, &after);
    assert_eq!(
        lines[..3],
        [
            "- a.B: proto field 3 (ordinal 2) is gone",
            "+ a.B.w (proto field 4) takes ordinal 3",
            "  ^ a.B: no other field moved, so the slot is held and existing consumers are unaffected. Regenerate and commit.",
        ]
    );
    assert_eq!(lines[3], "+ a.New is new (1 fields)");
    assert_eq!(lines[4], "- a.Gone is gone");
    assert_eq!(lines.len(), 5);
}

/// A group with a java package and a namespace.
fn group(jvm: &str, ns: &str) -> Group {
    Group {
        dir: "sensors/v1".into(),
        files: vec!["x.fbs".into()],
        namespace: ns.into(),
        jvm_package: jvm.into(),
        ..Group::default()
    }
}

#[test]
fn an_irreconcilable_java_package_is_reported_for_java_and_kotlin() {
    let groups = [group("com.acme", "sensors.v1")];
    let mut java = Vec::new();
    warn_unreconcilable_jvm(&mut java, &groups, &["java".to_string()]);
    let java = String::from_utf8_lossy(&java).into_owned();
    assert!(java.starts_with("warning: sensors/v1 declares java_package \"com.acme\", which flatc cannot emit over namespace \"sensors.v1\" — it supports only a prefix"));
    assert!(java.ends_with("The generated package will be \"sensors.v1\".\n    fix: make java_package end with the proto package, or set (buffers.v1.file).namespace to match\n"));
    let mut kotlin = Vec::new();
    warn_unreconcilable_jvm(&mut kotlin, &groups, &["kotlin-kmp".to_string()]);
    let kotlin = String::from_utf8_lossy(&kotlin).into_owned();
    assert!(kotlin.contains("but flatc has no Kotlin package option — the Java one does not apply — so the Kotlin output will declare \"sensors.v1\"."));
    assert!(
        kotlin.ends_with(
            "fix: set (buffers.v1.file).namespace to \"com.acme\" if the two must agree\n"
        )
    );
    let mut none = Vec::new();
    warn_unreconcilable_jvm(&mut none, &groups, &["go".to_string()]);
    assert!(none.is_empty());
    warn_unreconcilable_jvm(&mut none, &[group("", "sensors.v1")], &["java".to_string()]);
    assert!(none.is_empty());
}

#[test]
fn capnp_typescript_is_reported_once_for_a_nested_tree() {
    let entry = Entry {
        target: "capnp".into(),
        ..Entry::default()
    };
    let langs = ["ts".to_string(), "typescript".to_string()];
    let mut out = Vec::new();
    warn_capnp_typescript(&mut out, &entry, &[group("", "a")], &langs);
    let text = String::from_utf8_lossy(&out).into_owned();
    assert_eq!(
        text.matches("warning: capnp ts output is emitted into a nested tree")
            .count(),
        1
    );
    assert!(text.contains("(error TS2307).\n    fix: keep the schema to one directory"));
    let mut quiet = Vec::new();
    warn_capnp_typescript(
        &mut quiet,
        &Entry {
            target: "flatbuffers".into(),
            ..Entry::default()
        },
        &[group("", "a")],
        &langs,
    );
    warn_old_flatc_for_go(&mut quiet, &entry, &["go".to_string()]);
    assert!(quiet.is_empty());
}
