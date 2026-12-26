//! The graph built from kiln's IR, dumped in the format of the Go dumper, must
//! equal what the Go code built for every recorded case, line by line.

mod model;

use model::cases::{model_of, recorded};
use std::fs;

/// The cases the recording could not make a model of: protoc refused them, or
/// the plugin did (editions, which the plugin does not declare, and Go import
/// paths that are not valid). They are out of scope here.
const REFUSED: [&str; 5] = [
    "editions-2023",
    "editions-2024",
    "gopkg-mixed-onedir",
    "gopkg-onedir",
    "gopkg-top",
];

/// The lines that differ, as `case:line: expected / got`, at most a few.
fn differences(case: &str, want: &str, got: &str) -> Vec<String> {
    let (w, g): (Vec<&str>, Vec<&str>) = (want.lines().collect(), got.lines().collect());
    let mut out = Vec::new();
    for i in 0..w.len().max(g.len()) {
        let (a, b) = (
            w.get(i).copied().unwrap_or("<none>"),
            g.get(i).copied().unwrap_or("<none>"),
        );
        if a != b {
            out.push(format!("{case}:{}\n  want {a}\n  got  {b}", i + 1));
        }
    }
    out
}

#[test]
fn the_cases_without_a_model_are_the_refused_ones() {
    assert_eq!(recorded("err"), REFUSED);
}

#[test]
fn every_recorded_model_is_reproduced() {
    let cases = recorded("txt");
    assert!(
        cases.len() >= 26,
        "found only {} recorded models",
        cases.len()
    );
    let mut failed = Vec::new();
    for case in &cases {
        let path = model::cases::baseline()
            .join("model")
            .join(format!("{case}.txt"));
        let want = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let diff = differences(case, &want, &model_of(case));
        if !diff.is_empty() {
            let n = diff.len();
            failed.push(format!(
                "{} differing lines in {case}:\n{}",
                n,
                diff[..n.min(4)].join("\n")
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n"));
}
