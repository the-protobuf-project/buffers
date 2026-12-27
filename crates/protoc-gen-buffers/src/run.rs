//! The process: the version flag, the request on stdin, the response on stdout,
//! and the two ways to fail.

use crate::dupes;
use crate::generate::{Failure, generate};
use kiln_abi::plugin::Options;
use std::cell::RefCell;
use std::io::{Read, Write};
use std::sync::Once;

/// The name that every message of the plugin starts with.
const NAME: &str = "protoc-gen-buffers";

/// The version of the build: what `BUFFERS_VERSION` held when it was built, or
/// "dev". The banner of every generated file says it.
pub const VERSION: &str = match option_env!("BUFFERS_VERSION") {
    Some(v) => v,
    None => "dev",
};

/// What a run leaves behind.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// The exit status.
    pub code: i32,
    /// What goes to stdout: the response, or the version.
    pub stdout: Vec<u8>,
    /// What goes to stderr.
    pub stderr: Vec<u8>,
}

/// Sets up the header of the generated files, as the Go plugin does at start. The
/// header is one value for the process and takes two steps to set, so it is set once:
/// a second run in another thread, as in the tests, never sees it between the two.
pub fn setup() {
    static HEADER: Once = Once::new();
    HEADER.call_once(|| {
        buffers_core::provenance::set_tool(NAME);
        buffers_core::provenance::set_project("https://github.com/the-protobuf-project/buffers");
    });
}

/// Reports whether the arguments are one version flag.
fn is_version(args: &[String]) -> bool {
    matches!(args, [f] if f == "-version" || f == "--version")
}

/// How the plugin is served: it supports no editions, so protoc, buf and kiln
/// refuse such a file.
pub fn options() -> Options {
    Options {
        no_editions: true,
        ..Options::default()
    }
}

/// Runs the plugin with the arguments after the program name and the bytes of
/// stdin. Only a lone `-version` or `--version` is looked at; any other
/// argument is ignored, as protoc passes none.
pub fn execute(args: &[String], input: &[u8]) -> Outcome {
    if is_version(args) {
        return Outcome {
            stdout: format!("{NAME} {VERSION}\n").into_bytes(),
            ..Outcome::default()
        };
    }
    setup();
    dupes::reset();
    let mut stderr = Vec::new();
    let fatal = RefCell::new(None);
    let mut stdout = Vec::new();
    let served = options().serve(input, &mut stdout, |g| match generate(g, &mut stderr) {
        Ok(()) => Ok(()),
        Err(Failure::Generation(e)) => Err(e.into()),
        Err(Failure::Fatal(e)) => {
            *fatal.borrow_mut() = Some(e);
            Err("fatal".into())
        }
    });
    let mut failure = served.err().map(|e| e.to_string()).or_else(|| fatal.take());
    if failure.is_none() {
        match dupes::attach(std::mem::take(&mut stdout)) {
            Ok(bytes) => stdout = bytes,
            Err(e) => failure = Some(e),
        }
    }
    match failure {
        None => Outcome {
            code: 0,
            stdout,
            stderr,
        },
        Some(e) => {
            let _ = writeln!(stderr, "{NAME}: {e}");
            Outcome {
                code: 1,
                stdout: Vec::new(),
                stderr,
            }
        }
    }
}

/// Runs the plugin on the real stdin, stdout and stderr, and returns the exit
/// status.
pub fn main_code() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut input = Vec::new();
    if !is_version(&args)
        && let Err(e) = std::io::stdin().lock().read_to_end(&mut input)
    {
        eprintln!("{NAME}: {e}");
        return 1;
    }
    let out = execute(&args, &input);
    let mut stdout = std::io::stdout().lock();
    let wrote = stdout.write_all(&out.stdout).and_then(|()| stdout.flush());
    let _ = std::io::stderr().lock().write_all(&out.stderr);
    match wrote {
        Ok(()) => out.code,
        Err(e) => {
            eprintln!("{NAME}: {e}");
            1
        }
    }
}
