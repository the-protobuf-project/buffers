//! The runs whose Thrift order differs from the recording, on purpose.

use crate::decls::reordered;
use crate::model::cases::root;
use crate::targetkit::{Observed, Run, all_runs, compare, expected, prepare, request, show};
use crate::{run, seam};
use std::collections::BTreeMap;
use std::fs;

/// The kind of difference this test accepts.
const KIND: &str = "thrift-order";

/// The other kinds the list holds. `scripts/baseline/accepted.sh` checks them;
/// this test skips their lines.
const OTHER_KINDS: [&str; 3] = ["stdout", "stderr", "added-lines"];

/// The runs of kind `thrift-order`, as `case/run`. Each line is `RUN KIND ROW`,
/// tab separated; lines that start with `#` are comments. Lines of the other
/// known kinds are skipped; any other kind panics.
pub fn read() -> Vec<String> {
    let path = root().join("testdata/accepted-differences.tsv");
    let text = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let mut out = Vec::new();
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let cols: Vec<&str> = line.split('\t').collect();
        assert_eq!(
            cols.len(),
            3,
            "{}: want RUN, KIND, ROW: {line:?}",
            path.display()
        );
        assert!(
            cols[1] == KIND || OTHER_KINDS.contains(&cols[1]),
            "{}: unknown kind in {line:?}",
            path.display()
        );
        assert!(
            !cols[2].is_empty(),
            "{}: no row in {line:?}",
            path.display()
        );
        if cols[1] != KIND {
            continue;
        }
        out.push(cols[0].to_string());
    }
    out
}

/// Fails when a listed run is not a recorded run at all.
pub fn check_names(list: &[String]) {
    let known: Vec<String> = all_runs()
        .iter()
        .map(|r| format!("{}/{}", r.case, r.name))
        .collect();
    for name in list {
        assert!(
            known.contains(name),
            "accepted-differences.tsv: no recorded run {name}"
        );
    }
    let mut sorted = list.to_vec();
    sorted.sort();
    sorted.dedup();
    assert_eq!(
        sorted.len(),
        list.len(),
        "accepted-differences.tsv: a run is listed twice"
    );
}

/// What the plugin leaves for a run: as the kit runs it, but with its files kept.
fn observe(target: &str, r: &Run) -> Observed {
    let dir = prepare(target, r);
    let req = request(target, &dir, &r.params);
    let outcome = run::execute(&[], &req);
    let shown = show(&outcome, &req);
    let files: BTreeMap<String, Vec<u8>> = shown
        .files
        .into_iter()
        .map(|(n, c)| (n, c.into_bytes()))
        .collect();
    let lock = dir.join("buffers.lock");
    let observed = Observed {
        exit: shown.exit,
        stderr: shown.stderr.replace(&format!("{}/", dir.display()), ""),
        files,
        lock: lock.is_file().then(|| fs::read(&lock).unwrap_or_default()),
    };
    let _ = fs::remove_dir_all(&dir);
    observed
}

/// The problems of one run. An accepted run must differ in the order of the
/// declarations of at least one .thrift file and in nothing else; any other run
/// must not differ.
pub fn check_run(r: &Run, accepted: bool) -> Vec<String> {
    let id = format!("{}/{}", r.case, r.name);
    seam::take_rendered();
    let want = expected(r);
    let mut got = observe("thrift", r);
    if !accepted {
        return compare(&want, &got)
            .into_iter()
            .map(|d| format!("{id}: {d}"))
            .collect();
    }
    let mut out = Vec::new();
    let mut moved = 0;
    for (name, w) in &want.files {
        let Some(g) = got.files.get(name) else {
            continue;
        };
        if crate::targetkit::strip_header(w) == crate::targetkit::strip_header(g) {
            continue;
        }
        match reordered(name, w, g) {
            Ok(()) => moved += 1,
            Err(e) => out.push(format!("{id}: {name}: {e}")),
        }
        // What is left to compare is everything but the order.
        got.files.insert(name.clone(), w.clone());
    }
    if moved == 0 {
        out.push(format!(
            "{id}: listed as accepted, but no file differs from the recording"
        ));
    }
    out.extend(
        compare(&want, &got)
            .into_iter()
            .map(|d| format!("{id}: {d}")),
    );
    out
}
