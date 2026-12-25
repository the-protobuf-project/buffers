//! Runs the generator on each case in testdata, on the request that kiln
//! makes, and compares what it writes with the case's golden files. Run
//! "KILN_UPDATE=1 cargo test" or "kiln plugin test --update" to rewrite them.
//! kiln must be installed, or KILN must name it.

use kiln_abi::{golden, plugintest};

#[test]
fn cases() {
    crate::setup();
    for c in plugintest::cases("testdata") {
        let req = plugintest::request_with(&c.protos, &c.param, &c.imports);
        let got = plugintest::generate(&crate::options(), &req, crate::generate::generate);
        golden::check(&c.golden, &got);
        // A second run must write the same.
        golden::same(
            &got,
            &plugintest::generate(&crate::options(), &req, crate::generate::generate),
        );
    }
}
