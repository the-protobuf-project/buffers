//! What the tests with the real eRPC share: its programs, its sources, and a server and
//! a client that are run against each other.
#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

/// The exit status of a client that found nobody listening.
const REFUSED: i32 = 9;

/// A path below the crates directory, as an absolute one.
pub fn crates(rel: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(rel);
    std::path::absolute(path).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// The sources of eRPC, named by ERPC_HOME, when it and every program are there. What is
/// missing fails the test under BUFFERS_REQUIRE_TOOLCHAINS=1 and is named otherwise.
pub fn erpc_home(programs: &[&str]) -> Option<PathBuf> {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let absent = |p: &&&str| !std::env::split_paths(&path).any(|d| d.join(p).is_file());
    let mut missing: Vec<&str> = programs.iter().filter(absent).copied().collect();
    let home = std::env::var_os("ERPC_HOME").map(PathBuf::from);
    if !home.as_ref().is_some_and(|h| h.join("erpc_c").is_dir()) {
        missing.push("ERPC_HOME, the source of eRPC,");
    }
    if missing.is_empty() {
        return home.and_then(|h| std::path::absolute(h).ok());
    }
    let require = std::env::var("BUFFERS_REQUIRE_TOOLCHAINS").is_ok_and(|v| v == "1");
    assert!(!require, "{} not found", missing.join(", "));
    println!("skipped: {} not found", missing.join(", "));
    None
}

/// Runs a program to its end; a failure of it fails the test with all it printed.
pub fn must(cmd: &mut Command) {
    let out = cmd.output().unwrap_or_else(|e| panic!("run {cmd:?}: {e}"));
    assert!(
        out.status.success(),
        "{cmd:?}\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A port nobody listens on.
pub fn free_port() -> String {
    std::net::TcpListener::bind("127.0.0.1:0")
        .and_then(|l| l.local_addr())
        .map(|a| a.port().to_string())
        .unwrap_or_else(|e| panic!("port: {e}"))
}

/// Stops the server when the test ends, however it ends.
struct Server(Child);

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Starts the server, then the client until it finds the server listening. The client
/// must succeed; what both said is in the message when it does not. Returns what the client printed.
pub fn talk(server: &mut Command, client: &mut Command) -> String {
    let started = server.stdout(Stdio::null()).stderr(Stdio::piped()).spawn();
    let mut server = Server(started.unwrap_or_else(|e| panic!("run {server:?}: {e}")));
    for _ in 0..200 {
        let mut run = client
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap_or_else(|e| panic!("run {client:?}: {e}"));
        let mut ended = None;
        for _ in 0..600 {
            ended = run.try_wait().unwrap_or_else(|e| panic!("wait: {e}"));
            if ended.is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        if ended.is_none() {
            let _ = run.kill();
        }
        let out = run
            .wait_with_output()
            .unwrap_or_else(|e| panic!("wait: {e}"));
        if ended.is_some_and(|s| s.success()) {
            return String::from_utf8_lossy(&out.stdout).into_owned();
        }
        if out.status.code() != Some(REFUSED) {
            let _ = server.0.kill();
            let mut said = String::new();
            if let Some(mut err) = server.0.stderr.take() {
                let _ = std::io::Read::read_to_string(&mut err, &mut said);
            }
            panic!(
                "client {:?} {}{}\nserver {said}",
                out.status.code(),
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    panic!("nobody listened");
}
