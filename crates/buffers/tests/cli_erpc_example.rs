//! The programs of examples/erpc call each other, with the real erpcgen and the Python
//! library of eRPC (see cli_erpc_real.rs), and print what their README shows.

#[path = "erpc_support.rs"]
mod erpc_support;
#[path = "nanopb_support.rs"]
mod nanopb_support;

use erpc_support::{crates, erpc_home, free_port, talk};
use nanopb_support::{run_on, write};
use std::process::Command;

/// examples/erpc: its server and its client, as its README runs them.
#[test]
fn the_example_runs() {
    let Some(home) = erpc_home(&["erpcgen", "python3"]) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let root = crates("..");
    let text = format!(
        "version: v1\nproto:\n  paths: ['{0}/examples/erpc/proto']\n  imports: ['{0}/protobuf']\nout: generated\nlock: generated/buffers.lock\ngenerate:\n  - target: erpc\n    languages: [python]\n",
        root.display()
    );
    write(&dir.path().join("buffers.yaml"), &text);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let (_, err, code) = run_on(dir.path(), &path, &["generate"]);
    assert_eq!(code, 0, "{err}");
    for made in ["erpc/services.erpc", "buffers.lock"] {
        let read = |base: &std::path::Path| {
            let path = base.join("generated").join(made);
            let text = std::fs::read_to_string(&path);
            text.unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        };
        // The committed files are current.
        assert_eq!(
            read(dir.path()),
            read(&root.join("examples/erpc")),
            "{made}"
        );
    }
    let roots = [
        home.join("erpc_python"),
        dir.path().join("generated/erpc-python"),
    ];
    let roots = std::env::join_paths(roots).unwrap_or_default();
    let port = free_port();
    let program = |name: &str| {
        let mut cmd = Command::new("python3");
        cmd.arg("-B")
            .arg(crates(&format!("../examples/erpc/{name}.py")))
            .arg(&port)
            .env("PYTHONPATH", &roots);
        cmd
    };
    let said = talk(&mut program("server"), &mut program("client"));
    let readme = std::fs::read_to_string(crates("../examples/erpc/README.md"));
    let readme = readme.unwrap_or_else(|e| panic!("README.md: {e}"));
    assert_eq!(said.lines().count(), 4, "{said}");
    for line in said.lines() {
        assert!(readme.contains(line), "not in the README: {line}");
    }
}
