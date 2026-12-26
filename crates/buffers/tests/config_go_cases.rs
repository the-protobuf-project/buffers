//! Inputs measured against the Go loader (v0.2.4): what it accepts, what it
//! refuses, and the sentences that come from this repository's own code.
//! Sentences from the YAML library are not compared, only accept or refuse.

use buffers::config;
use std::error::Error;

type Res = Result<(), Box<dyn Error>>;

const MINIMAL: &str = "proto:\n  paths: [proto]\nout: out\ngenerate:\n  - target: capnp\n";

/// Loads `body` as a file; the error text has the temp path replaced by `P`.
fn load_bytes(body: &[u8]) -> Result<Result<config::Config, String>, Box<dyn Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir
        .path()
        .join("buffers.yaml")
        .to_string_lossy()
        .into_owned();
    std::fs::write(&path, body)?;
    Ok(config::load(&path).map_err(|e| e.to_string().replace(&path, "P")))
}

/// The error text of a body, empty when it loads.
fn err_of(body: &str) -> Result<String, Box<dyn Error>> {
    Ok(load_bytes(body.as_bytes())?.err().unwrap_or_default())
}

#[test]
fn no_document_is_end_of_input() -> Res {
    for body in ["", "\n\n\n", "# only\n# comments\n", "   \n", "\u{feff}"] {
        assert_eq!(err_of(body)?, "parse P: EOF", "{body:?}");
    }
    // A UTF-16 byte-order mark with nothing after it is the same.
    assert_eq!(
        load_bytes(&[0xff, 0xfe])?.err().as_deref(),
        Some("parse P: EOF")
    );
    Ok(())
}

#[test]
fn null_documents_are_an_empty_config() -> Res {
    let want = "P: 3 problem(s):\n  - generate is empty; name at least one target to render\n  - proto needs either paths (directories of .proto files) or descriptor_set (a prebuilt FileDescriptorSet)\n  - version is required (\"v1\" is the only supported value)";
    for body in ["---\n", "null\n", "~\n", "# c\nnull\n", "---\n---\n"] {
        assert_eq!(err_of(body)?, want, "{body:?}");
    }
    assert!(
        err_of("...\n")?.starts_with("parse P: "),
        "a lone document end"
    );
    Ok(())
}

#[test]
fn version_spellings() -> Res {
    let required = "P: 1 problem(s):\n  - version is required (\"v1\" is the only supported value)";
    let refused = |v: &str| {
        format!(
            "P: 1 problem(s):\n  - version \"{v}\" is not supported by this build (expected \"v1\")"
        )
    };
    for (given, want) in [
        ("version: v1\n", String::new()),
        ("version: \"v1\"\n", String::new()),
        ("version: 1\n", refused("1")),
        ("version: \"1\"\n", refused("1")),
        ("version: 1.0\n", refused("1.0")),
        ("version: 2\n", refused("2")),
        ("version: V1\n", refused("V1")),
        ("version: \" v1\"\n", refused(" v1")),
        ("version: yes\n", refused("yes")),
        ("version: true\n", refused("true")),
        ("version: 0x1\n", refused("0x1")),
        ("version: |\n  v1\n", refused("v1\\n")),
        ("version: \"\"\n", required.to_string()),
        ("version: \"  \"\n", required.to_string()),
        ("version:\n", required.to_string()),
        ("version: ~\n", required.to_string()),
        ("", required.to_string()),
    ] {
        assert_eq!(err_of(&format!("{given}{MINIMAL}"))?, want, "{given:?}");
    }
    Ok(())
}

#[test]
fn version_of_a_wrong_shape_is_a_parse_error() -> Res {
    for given in ["version: [v1]\n", "version: {a: b}\n"] {
        assert!(
            err_of(&format!("{given}{MINIMAL}"))?.starts_with("parse P: "),
            "{given:?}"
        );
    }
    Ok(())
}

#[test]
fn only_the_first_document_is_read() -> Res {
    let bad = format!("version: v1\n{MINIMAL}---\n: : bad [\n");
    assert_eq!(err_of(&bad)?, "");
    let other = format!("version: v1\n{MINIMAL}---\nversion: v9\n");
    assert_eq!(err_of(&other)?, "");
    Ok(())
}

#[test]
fn text_encodings() -> Res {
    let body = format!("version: v1\n{MINIMAL}");
    let mut bom = vec![0xef, 0xbb, 0xbf];
    bom.extend(body.bytes());
    assert!(load_bytes(&bom)?.is_ok(), "UTF-8 byte-order mark");
    for le in [true, false] {
        let mut wide = if le {
            vec![0xff, 0xfe]
        } else {
            vec![0xfe, 0xff]
        };
        for u in body.encode_utf16() {
            wide.extend(if le { u.to_le_bytes() } else { u.to_be_bytes() });
        }
        assert!(load_bytes(&wide)?.is_ok(), "UTF-16, little endian {le}");
    }
    let mut bad = body.into_bytes();
    bad.splice(3..3, [0xff]);
    assert_eq!(
        load_bytes(&bad)?.err().as_deref(),
        Some("parse P: yaml: invalid leading UTF-8 octet")
    );
    Ok(())
}

#[test]
fn malformed_input_is_refused() -> Res {
    let ok = format!("version: v1\n{MINIMAL}");
    for (name, body) in [
        ("unknown key", format!("{ok}bogus: 1\n")),
        (
            "unknown nested key",
            ok.replacen("paths: [proto]", "paths: [proto]\n  bogus: 1", 1),
        ),
        ("duplicate key", format!("{ok}version: v1\n")),
        ("wrong type", ok.replacen("out: out", "out: [a]", 1)),
        (
            "scalar for a list",
            ok.replacen("paths: [proto]", "paths: proto", 1),
        ),
        ("list at the top", "- a\n".to_string()),
        ("scalar at the top", "hello\n".to_string()),
        ("tab", "version: v1\nproto:\n\tpaths: [proto]\n".to_string()),
        ("open bracket", "version: [\n".to_string()),
    ] {
        let err = err_of(&body)?;
        assert!(err.starts_with("parse P: "), "{name}: {err}");
    }
    Ok(())
}

#[test]
fn unreadable_paths() -> Res {
    let dir = tempfile::tempdir()?;
    let root = dir.path();
    let as_dir = root.join("buffers.yaml");
    std::fs::create_dir(&as_dir)?;
    let p = as_dir.to_string_lossy().into_owned();
    let got = config::load(&p).err().map(|e| e.to_string());
    assert_eq!(got, Some(format!("read {p}: read {p}: is a directory")));

    std::fs::write(root.join("f"), "x")?;
    let p = root.join("f/buffers.yaml").to_string_lossy().into_owned();
    let got = config::load(&p).err().map(|e| e.to_string());
    assert_eq!(got, Some(format!("read {p}: open {p}: not a directory")));
    Ok(())
}

#[test]
fn quoted_version_uses_go_quoting() -> Res {
    let err = err_of(&format!("version: \"a\\x01\\xa0\"\n{MINIMAL}"))?;
    let want = format!("version \"a\\x01\\{}00a0\" is not supported", "u");
    assert!(err.contains(&want), "{err}");
    Ok(())
}
