//! Writing the ledger: one step, the old file's mode and links, and turns.

use buffers_core::ledger::{WriteError, guard, replace};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fresh directory, removed when dropped.
struct Dir(PathBuf);

impl Dir {
    fn new() -> Self {
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let at = std::env::temp_dir().join(format!("ledger-store-{}-{n}", std::process::id()));
        fs::create_dir_all(&at).unwrap_or_else(|e| panic!("mkdir: {e}"));
        Dir(at)
    }

    /// The names in the directory, sorted.
    fn names(&self) -> Vec<String> {
        let mut out: Vec<String> = fs::read_dir(&self.0)
            .unwrap_or_else(|e| panic!("read_dir: {e}"))
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        out.sort();
        out
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn replace_makes_and_replaces_and_leaves_nothing_else() {
    let d = Dir::new();
    let p = d.0.join("buffers.lock");
    replace(&p, b"a much longer first text").unwrap();
    replace(&p, b"short").unwrap();
    assert_eq!(fs::read(&p).unwrap(), b"short");
    assert_eq!(d.names(), ["buffers.lock"]);
}

#[test]
fn a_directory_is_an_open_error() {
    let d = Dir::new();
    assert!(matches!(replace(&d.0, b"x"), Err(WriteError::Open(_))));
}

#[cfg(unix)]
#[test]
fn the_mode_of_the_old_file_stays_and_a_read_only_one_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let d = Dir::new();
    let p = d.0.join("buffers.lock");
    fs::write(&p, "old").unwrap();
    fs::set_permissions(&p, fs::Permissions::from_mode(0o600)).unwrap();
    replace(&p, b"new").unwrap();
    assert_eq!(
        fs::metadata(&p).unwrap().permissions().mode() & 0o777,
        0o600
    );
    fs::set_permissions(&p, fs::Permissions::from_mode(0o444)).unwrap();
    // Root may write to it all the same; nobody else may.
    if fs::OpenOptions::new().write(true).open(&p).is_err() {
        assert!(matches!(replace(&p, b"no"), Err(WriteError::Open(_))));
        assert_eq!(fs::read(&p).unwrap(), b"new");
    }
}

#[cfg(unix)]
#[test]
fn a_link_stays_a_link() {
    let d = Dir::new();
    let (real, link) = (d.0.join("real.lock"), d.0.join("buffers.lock"));
    std::os::unix::fs::symlink(&real, &link).unwrap();
    // First to a file that does not exist yet, then to one that does.
    for body in ["one", "two"] {
        replace(&link, body.as_bytes()).unwrap();
        assert!(fs::symlink_metadata(&link).unwrap().is_symlink());
        assert_eq!(fs::read_to_string(&real).unwrap(), body);
    }
}

#[test]
fn an_empty_path_has_no_turn() {
    assert!(!guard("").is_held());
}

/// Eight writers each add a line to what they read. Without turns some of the
/// lines are lost, and without a write in one step a reader meets half a file.
#[test]
fn runs_take_turns_and_no_reader_meets_half_a_file() {
    let d = Dir::new();
    let p = d.0.join("sub/../buffers.lock");
    fs::create_dir_all(d.0.join("sub")).unwrap();
    let path = p.to_string_lossy().into_owned();
    replace(&p, b"start\nend\n").unwrap();
    std::thread::scope(|s| {
        for w in 0..8 {
            let path = &path;
            s.spawn(move || {
                for i in 0..20 {
                    let turn = guard(path);
                    assert!(turn.is_held());
                    let old = fs::read_to_string(path).unwrap();
                    let new = old.replace("end\n", &format!("{w}.{i}\nend\n"));
                    replace(path.as_ref(), new.as_bytes()).unwrap();
                }
            });
        }
        s.spawn(|| {
            for _ in 0..300 {
                let text = fs::read_to_string(&path).unwrap();
                assert!(text.starts_with("start\n") && text.ends_with("end\n"));
            }
        });
    });
    assert_eq!(fs::read_to_string(&p).unwrap().lines().count(), 2 + 8 * 20);
}
