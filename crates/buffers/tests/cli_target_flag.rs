//! `--target` is a string-slice flag: malformed comma-separated text fails as
//! cobra reports it, and a well-formed list is split as CSV.

use buffers::cli::run;
use buffers::config::Config;
use buffers::pipeline::{FileMeta, Pipeline, RenderRequest, Sink};
use buffers_core::diag::Diagnostic;
use buffers_core::ledger::Lock;

/// A pipeline that has nothing to build: every build fails.
struct NotImplemented;

impl Pipeline for NotImplemented {
    type Model = ();

    fn build(&self, _cfg: &Config) -> Result<(), String> {
        Err("not implemented yet".to_string())
    }

    fn render(
        &self,
        _cfg: &Config,
        _model: &(),
        _req: &RenderRequest<'_>,
        _sink: &mut dyn Sink,
    ) -> Result<(), String> {
        Err("not implemented yet".to_string())
    }

    fn lock(&self, _model: &()) -> Option<Lock> {
        None
    }

    fn diagnostics(&self, _model: &()) -> Vec<Diagnostic> {
        Vec::new()
    }

    fn files(&self, _model: &()) -> Vec<FileMeta> {
        Vec::new()
    }
}

/// Runs `generate -t VALUE -c nosuch.yaml` and returns what it printed on stderr.
fn target(value: &str) -> String {
    let args: Vec<String> = ["generate", "-t", value, "-c", "nosuch.yaml"]
        .map(String::from)
        .to_vec();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    run(&args, &NotImplemented, &mut out, &mut err);
    String::from_utf8_lossy(&err).into_owned()
}

/// What cobra says about a value it cannot split.
fn bad(quoted: &str, why: &str) -> String {
    format!("Error: invalid argument {quoted} for \"-t, --target\" flag: {why}\n")
}

const OPEN: &str = "extraneous or missing \" in quoted-field";
const BARE: &str = "bare \" in non-quoted-field";
const MISSING: &str = "Error: read nosuch.yaml: open nosuch.yaml: no such file or directory\n";

#[test]
fn a_stray_quote_fails_with_its_line_and_column() {
    let cases: [(&str, &str, String); 9] = [
        (
            "a\"b",
            "\"a\\\"b\"",
            format!("parse error on line 1, column 2: {BARE}"),
        ),
        (
            "\"a",
            "\"\\\"a\"",
            format!("parse error on line 1, column 3: {OPEN}"),
        ),
        (
            "a,\"b",
            "\"a,\\\"b\"",
            format!("parse error on line 1, column 5: {OPEN}"),
        ),
        (
            "\"a\"b",
            "\"\\\"a\\\"b\"",
            format!("parse error on line 1, column 3: {OPEN}"),
        ),
        (
            "a, \"b\"",
            "\"a, \\\"b\\\"\"",
            format!("parse error on line 1, column 4: {BARE}"),
        ),
        (
            "\"",
            "\"\\\"\"",
            format!("parse error on line 1, column 2: {OPEN}"),
        ),
        (
            "x,\"y\"z,w",
            "\"x,\\\"y\\\"z,w\"",
            format!("parse error on line 1, column 5: {OPEN}"),
        ),
        (
            "\"a\nb",
            "\"\\\"a\\nb\"",
            format!("record on line 1; parse error on line 2, column 2: {OPEN}"),
        ),
        ("\n", "\"\\n\"", "EOF".to_string()),
    ];
    for (value, quoted, why) in cases {
        assert_eq!(target(value), bad(quoted, &why), "{value:?}");
    }
}

#[test]
fn well_formed_values_pass_on_to_the_command() {
    for value in ["a,,b", "\"a\"\"b\",c", "\"a\nb\"", "\"a\",", "capnp,ros"] {
        assert_eq!(target(value), MISSING, "{value:?}");
    }
}
