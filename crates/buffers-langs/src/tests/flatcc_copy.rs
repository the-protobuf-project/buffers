//! The temporary copy flatcc runs in: it holds the declaration, the user's files
//! stay as they were, and the copy is gone afterwards, however the run ended.

use super::support::{TempDir, seed, strings};
use crate::Request;
use crate::flatcc_decl::declare;
use crate::run::run_with;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const SHARED: &str =
    "include \"b.fbs\";\n\nnamespace n;\ntable T {\n  s:string (id: 0, shared);\n}\n";
const PLAIN: &str = "namespace n;\ntable B { a:int (id: 0); }\n";

/// A stand-in flatcc that copies every .fbs of its working directory into
/// `record`, notes the directory, then exits with `code`.
fn fake(dir: &TempDir, record: &str, code: i32) -> PathBuf {
    let path = PathBuf::from(format!("{}/flatcc", dir.path()));
    let body = format!(
        "#!/bin/sh\npwd > '{record}.cwd'\nfor f in *.fbs; do cat \"$f\" > '{record}.'\"$f\"; done\nexit {code}\n"
    );
    fs::write(&path, body).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// A request over the two seeded files.
fn request(schema: &TempDir, out: &TempDir) -> Request {
    Request {
        target: "flatbuffers".into(),
        language: "c".into(),
        schema_dir: schema.path(),
        out_dir: format!("{}/gen", out.path()),
        files: strings(&["a.fbs"]),
        ..Request::default()
    }
}

/// Runs the request with a stand-in that exits with `code`; returns what the
/// stand-in saw and the result.
fn go(code: i32) -> (TempDir, String, Result<(), crate::Error>) {
    let schema = seed(&[("a.fbs", SHARED), ("b.fbs", PLAIN)]);
    let out = TempDir::new();
    let bin = TempDir::new();
    let record = format!("{}/seen", bin.path());
    let tool = fake(&bin, &record, code);
    let result = run_with(&request(&schema, &out), &|_| Some(tool.clone()));
    (bin, record, result.map(|_| ()))
}

#[test]
fn the_copy_holds_the_declaration_on_the_namespace_line_and_nothing_else_moves() {
    let (_bin, record, result) = go(0);
    result.unwrap();
    let a = fs::read_to_string(format!("{record}.a.fbs")).unwrap();
    let want = SHARED.replace("namespace n;", "namespace n; attribute \"shared\";");
    assert_eq!(a, want);
    assert_eq!(a.lines().count(), SHARED.lines().count(), "no line moves");
    let b = fs::read_to_string(format!("{record}.b.fbs")).unwrap();
    assert_eq!(b, PLAIN, "a file that does not use it is not touched");
}

#[test]
fn the_users_files_are_untouched_and_the_copy_is_gone_after_success_and_failure() {
    for code in [0, 255] {
        let schema = seed(&[("a.fbs", SHARED), ("b.fbs", PLAIN)]);
        let before = [fs::read(format!("{}/a.fbs", schema.path())).unwrap()];
        let out = TempDir::new();
        let bin = TempDir::new();
        let record = format!("{}/seen", bin.path());
        let tool = fake(&bin, &record, code);
        let result = run_with(&request(&schema, &out), &|_| Some(tool.clone()));
        assert_eq!(result.is_ok(), code == 0);
        let after = [fs::read(format!("{}/a.fbs", schema.path())).unwrap()];
        assert_eq!(before, after, "exit {code}");
        let cwd = fs::read_to_string(format!("{record}.cwd")).unwrap();
        assert!(!std::path::Path::new(cwd.trim()).exists(), "left {cwd}");
        assert_ne!(
            fs::canonicalize(cwd.trim()).ok(),
            fs::canonicalize(schema.path()).ok()
        );
    }
}

#[test]
fn declare_changes_only_the_namespace_line_and_keeps_line_ends() {
    let body = b"// shared (id: 0)\r\ninclude \"x.fbs\";\r\nnamespace a.b;\r\ntable T { s:string (shared); }\r\n";
    assert_eq!(
        declare(body),
        b"// shared (id: 0)\r\ninclude \"x.fbs\";\r\nnamespace a.b; attribute \"shared\";\r\ntable T { s:string (shared); }\r\n"
    );
    assert_eq!(
        declare(b"namespace a;\n// (shared)\n"),
        b"namespace a;\n// (shared)\n"
    );
    assert_eq!(
        declare(b"table T { s:string (shared); }"),
        b"table T { s:string (shared); }"
    );
    let bytes = [0xff, b'\n'];
    assert_eq!(declare(&bytes), bytes);
}
