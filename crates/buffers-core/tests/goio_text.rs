//! The shared wording of I/O errors, one test per behaviour kept.

use buffers_core::goio::{
    config_open_reason, go_text, lock_open_reason, open_error, os_text, read_error, reason,
};
use std::io::{Error, ErrorKind};

fn os(code: i32) -> Error {
    Error::from_raw_os_error(code)
}

#[test]
fn the_command_wording_respells_five_kinds() {
    assert_eq!(reason(&os(2)), "no such file or directory");
    assert_eq!(reason(&os(13)), "permission denied");
    assert_eq!(reason(&os(21)), "is a directory");
    assert_eq!(reason(&os(20)), "not a directory");
    assert_eq!(reason(&os(17)), "file exists");
    assert_eq!(reason(&os(28)), "no space left on device");
    assert_eq!(open_error("p", &os(2)), "open p: no such file or directory");
    assert_eq!(read_error("p", &os(21)), "read p: is a directory");
    assert_eq!(read_error("p", &os(13)), "open p: permission denied");
}

#[test]
fn the_config_wording_matches_the_commands_for_os_errors() {
    for code in [2, 13, 21, 20, 17, 28] {
        assert_eq!(
            config_open_reason("p", &os(code)),
            read_error("p", &os(code))
        );
    }
}

#[test]
fn a_kind_without_a_code_shows_where_the_wordings_differ() {
    let e: Error = ErrorKind::AlreadyExists.into();
    assert_eq!(reason(&e), "file exists");
    assert_eq!(config_open_reason("p", &e), "open p: entity already exists");
    assert_eq!(go_text(&e), "entity already exists");
    assert_eq!(os_text(&e), "entity already exists");
    let e: Error = ErrorKind::NotFound.into();
    assert_eq!(reason(&e), "no such file or directory");
    assert_eq!(os_text(&e), "entity not found");
}

#[test]
fn the_cut_of_the_os_code_differs_by_wording() {
    let e = Error::other("Bad (os error x) (os error 1)");
    assert_eq!(reason(&e), "bad (os error x)");
    assert_eq!(go_text(&e), "bad");
    assert_eq!(os_text(&e), "bad (os error x) (os error 1)");
    assert_eq!(os_text(&os(28)), "no space left on device");
}

#[test]
fn the_ledger_wording_keeps_the_code() {
    assert_eq!(lock_open_reason("p", &os(13)), "open p: permission denied");
    assert_eq!(lock_open_reason("p", &os(21)), "read p: is a directory");
    assert_eq!(
        lock_open_reason("p", &os(28)),
        "open p: No space left on device (os error 28)"
    );
}

/// Go: `open afile/buffers.lock: not a directory`, measured on the old tool.
#[test]
fn the_ledger_wording_spells_not_a_directory_as_go_does() {
    assert_eq!(
        lock_open_reason("afile/buffers.lock", &os(20)),
        "open afile/buffers.lock: not a directory"
    );
}
