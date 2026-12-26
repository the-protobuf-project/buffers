//! The cases of `testdata`, the ones `kiln plugin test` runs: each is compared
//! with its `golden` directory, and a second run must write the same.
//!
//! The goldens are made by `kiln plugin test --update` once the target of a case
//! is written; until then the test is ignored, because the output of a target
//! that is not written is no golden.

use crate::generate::{Failure, generate};
use crate::run::{options, setup};
use kiln_abi::{golden, plugintest};

/// Runs the plugin on a request the way the scaffold's test does, with the
/// warnings dropped.
fn written(req: &[u8]) -> std::collections::BTreeMap<String, String> {
    plugintest::generate(&options(), req, |g| {
        generate(g, &mut std::io::sink()).map_err(|e| match e {
            Failure::Fatal(t) | Failure::Generation(t) => t.into(),
        })
    })
}

#[test]
#[ignore = "the goldens wait for the targets"]
fn cases() {
    setup();
    for c in plugintest::cases("testdata") {
        let req = plugintest::request_with(&c.protos, &c.param, &c.imports);
        let got = written(&req);
        golden::check(&c.golden, &got);
        golden::same(&got, &written(&req));
    }
}

#[test]
fn every_case_has_a_target_and_the_protos_of_a_baseline_case() {
    let cases = plugintest::cases("testdata");
    assert_eq!(cases.len(), 5);
    let mut targets: Vec<&str> = cases
        .iter()
        .map(|c| c.param.split(',').next().unwrap_or(""))
        .collect();
    targets.sort_unstable();
    assert_eq!(
        targets,
        [
            "target=capnp",
            "target=flatbuffers",
            "target=ros",
            "target=thrift",
            "target=wire"
        ]
    );
    for c in &cases {
        assert!(c.protos.is_dir() && c.imports.as_ref().is_some_and(|i| i.is_dir()));
        assert!(c.param.ends_with(",lock="), "{}", c.name);
    }
}
