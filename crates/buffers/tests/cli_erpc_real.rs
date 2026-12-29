//! The real eRPC: `buffers generate` runs erpcgen over the case calls-erpc, and a client
//! and a server made from it call each other over TCP, C with Python both ways and Java
//! with Python.
//!
//! erpcgen, cc, c++, python3 and javac are taken from PATH, and ERPC_HOME names the
//! source tree of the same eRPC release, for its libraries (erpc_c, erpc_python,
//! erpc_java). Something missing fails the tests when BUFFERS_REQUIRE_TOOLCHAINS=1 and is
//! named in one line otherwise.

#[path = "erpc_support.rs"]
mod erpc_support;
#[path = "nanopb_support.rs"]
mod nanopb_support;

use erpc_support::{crates, erpc_home, free_port, must, talk};
use nanopb_support::{read_tree, run_on, write};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `buffers generate` for the erpc target in `dir`.
fn generate(dir: &Path, protos: &Path, imports: &Path, languages: &str) {
    let text = format!(
        "version: v1\nproto:\n  paths: ['{}']\n  imports: ['{}']\nout: out\ngenerate:\n  - target: erpc\n    languages: [{languages}]\n",
        protos.display(),
        imports.display()
    );
    write(&dir.join("buffers.yaml"), &text);
    let path = std::env::var_os("PATH").unwrap_or_default();
    let (_, err, code) = run_on(dir, &path, &["generate"]);
    assert_eq!(code, 0, "{err}");
}

/// Compiles the C program of one end with the generated code and the library of eRPC.
/// The program is C and sees the generated headers as C; the rest is C++.
fn build(dir: &Path, home: &Path, end: &str) -> PathBuf {
    let (c, made) = (home.join("erpc_c"), dir.join("out/erpc-c"));
    // A message must fit a buffer, which has 256 bytes when nothing else is said.
    let mut includes = vec![
        format!("-I{}", made.display()),
        "-DERPC_DEFAULT_BUFFER_SIZE=1024".into(),
    ];
    for d in ["infra", "port", "config", "setup", "transports"] {
        includes.push(format!("-I{}", c.join(d).display()));
    }
    let object = dir.join(format!("{end}.o"));
    must(
        Command::new("cc")
            .args(["-std=c11", "-Wall", "-Wextra", "-Werror", "-c"])
            .args(&includes)
            .arg(crates(&format!("buffers/tests/erpc/{end}.c")))
            .arg("-o")
            .arg(&object),
    );
    let mut sources: Vec<PathBuf> = read_tree(dir)
        .keys()
        .filter(|f| f.ends_with(&format!("_{end}.cpp")) || f.ends_with("_interface.cpp"))
        .map(|f| dir.join(f))
        .collect();
    assert_eq!(sources.len(), 6, "{sources:?}");
    let library = [
        "infra/erpc_basic_codec.cpp",
        "infra/erpc_crc16.cpp",
        "infra/erpc_framed_transport.cpp",
        "infra/erpc_message_buffer.cpp",
        "infra/erpc_message_loggers.cpp",
        "infra/erpc_utils.cpp",
        "port/erpc_port_stdlib.cpp",
        "port/erpc_threading_pthreads.cpp",
        "setup/erpc_setup_mbf_dynamic.cpp",
        "setup/erpc_setup_tcp.cpp",
        "transports/erpc_tcp_transport.cpp",
    ];
    sources.extend(library.map(|f| c.join(f)));
    sources.extend(match end {
        "client" => vec![
            c.join("infra/erpc_client_manager.cpp"),
            c.join("setup/erpc_client_setup.cpp"),
        ],
        _ => vec![
            c.join("infra/erpc_server.cpp"),
            c.join("infra/erpc_simple_server.cpp"),
            c.join("setup/erpc_server_setup.cpp"),
        ],
    });
    let program = dir.join(end);
    must(
        Command::new("c++")
            .args(["-std=c++11", "-pthread"])
            .args(&includes)
            .arg(&object)
            .args(&sources)
            .arg("-o")
            .arg(&program),
    );
    program
}

/// A Python program of these tests, with eRPC's runtime and the generated code.
fn python(dir: &Path, home: &Path, script: &str, port: &str) -> Command {
    let mut cmd = Command::new("python3");
    cmd.args(["-B", "-I"])
        .arg(crates(&format!("buffers/tests/erpc/{script}")))
        .arg(home.join("erpc_python"))
        .arg(dir.join("out/erpc-python"))
        .arg(port);
    cmd
}

#[test]
fn c_and_python_call_each_other() {
    let Some(home) = erpc_home(&["erpcgen", "cc", "c++", "python3"]) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let case = crates("protoc-gen-buffers/testdata/calls-erpc");
    generate(
        dir.path(),
        &case.join("proto"),
        &case.join("imports"),
        "c, python",
    );
    let port = free_port();
    talk(
        Command::new(build(dir.path(), &home, "server")).arg(&port),
        python(dir.path(), &home, "peer.py", &port).arg("call"),
    );
    let port = free_port();
    talk(
        python(dir.path(), &home, "peer.py", &port).arg("serve"),
        Command::new(build(dir.path(), &home, "client")).arg(&port),
    );
}

#[test]
fn java_calls_python() {
    let Some(home) = erpc_home(&["erpcgen", "python3", "java", "javac"]) else {
        return;
    };
    let dir = tempfile::tempdir().unwrap_or_else(|e| panic!("tempdir: {e}"));
    let imports = crates("protoc-gen-buffers/testdata/calls-erpc/imports");
    let ours = crates("buffers/tests/erpc/java");
    generate(dir.path(), &ours, &imports, "python, java");
    // eRPC 1.14.0 names this class of another library for a buffer it always leaves
    // null. SerialTransport needs a library for serial ports and is not used here.
    let stub = dir.path().join("stub/groovyjarjarantlr/ByteBuffer.java");
    write(
        &stub,
        "package groovyjarjarantlr;\npublic class ByteBuffer {}\n",
    );
    let roots = [
        dir.path().join("stub"),
        dir.path().join("out/erpc-java"),
        home.join("erpc_java/src/main/java"),
    ];
    let source_path = std::env::join_paths(roots).unwrap_or_default();
    let classes = dir.path().join("classes");
    must(
        Command::new("javac")
            .arg("-sourcepath")
            .arg(source_path)
            .arg("-d")
            .arg(&classes)
            .arg(ours.join("Main.java")),
    );
    let port = free_port();
    talk(
        &mut python(dir.path(), &home, "java/mirror.py", &port),
        Command::new("java")
            .arg("-cp")
            .arg(&classes)
            .args(["Main", &port]),
    );
}
