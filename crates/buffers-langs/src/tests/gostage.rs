//! What makes a rerun safe: never overwriting a file that is already there, and
//! replacing last run's output rather than accumulating beside it.

use super::support::{TempDir, seed, strings, tree, write};
use crate::gostage::move_tree;
use crate::rename_go_files;
use std::fs;

#[test]
fn renaming_never_overwrites_an_existing_file() {
    // A directory can hold both PointCloud.go and an already-correct
    // point_cloud.go. Renaming in one pass would hand point_cloud.go to whichever
    // the walk reached first and destroy the other.
    let dir = seed(&[
        ("PointCloud.go", "package p // from PointCloud.go\n"),
        ("point_cloud.go", "package p // pre-existing\n"),
    ]);
    rename_go_files(&dir.path()).unwrap();
    let got = tree(&dir.path());
    assert_eq!(
        got.len(),
        2,
        "files = {got:?}, want 2: a rename overwrote one"
    );
    // The already-correct file keeps its name and contents; the renamed one takes
    // a suffix rather than the occupied name.
    let body = fs::read_to_string(format!("{}/point_cloud.go", dir.path())).unwrap();
    assert!(
        body.contains("pre-existing"),
        "point_cloud.go contains {body:?}, want the pre-existing file"
    );
}

#[test]
fn run_with_go_rename_is_idempotent() {
    // The reason renaming is staged: flatc re-emits PascalCase every run, so a
    // second pass over the output directory would dedup last run's file against
    // this run's and declare every type twice.
    let out = TempDir::new();
    for _ in 0..2 {
        let staging = TempDir::new();
        write(
            &format!("{}/CreateSensorRequest.go", staging.path()),
            "package p\n\ntype CreateSensorRequest struct{}\n",
        );
        rename_go_files(&staging.path()).unwrap();
        move_tree(&staging.path(), &out.path()).unwrap();
    }
    let want = strings(&["create_sensor_request.go"]);
    assert_eq!(
        tree(&out.path()),
        want,
        "the second run accumulated instead of replacing"
    );
}

#[test]
fn rename_is_idempotent() {
    // A second pass must not rename already-correct names into sensor2.go.
    let dir = seed(&[("Sensor.go", "package p\n")]);
    rename_go_files(&dir.path()).unwrap();
    let first = tree(&dir.path());
    let n = rename_go_files(&dir.path()).unwrap();
    assert_eq!(n, 0, "a second pass renamed {n} files, want 0");
    assert_eq!(first, tree(&dir.path()), "a second pass changed the tree");
}
