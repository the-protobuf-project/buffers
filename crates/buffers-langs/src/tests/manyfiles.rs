//! FlatBuffers Rust and Dart over a schema of several files and directories:
//! the references between the files flatc writes have to resolve.

use super::support::{TempDir, require_tool, seed, strings, tree};
use crate::{Group, dart_imports_need_fixing, fix_dart_imports, group_files, plan, run};
use std::fs;

/// Two packages; the second uses an enum and a table of the first.
const COMMON: &str = "// notes on common.v1.Color\nnamespace common.v1;\nenum Color : int { RED = 0, BLUE = 1 }\ntable Money { units: long; }\n";
const ORDER: &str = "include \"common/v1/common.fbs\";\nnamespace shop.v1;\n/// See common.v1.Color.\ntable Order { color: common.v1.Color; price: common.v1.Money; all: [common.v1.Color]; }\n";
/// A file beside the first one of its directory.
const CART: &str =
    "include \"shop/v1/order.fbs\";\nnamespace shop.v1;\ntable Cart { orders: [Order]; }\n";

fn schema() -> TempDir {
    seed(&[
        ("common/v1/common.fbs", COMMON),
        ("shop/v1/order.fbs", ORDER),
        ("shop/v1/cart.fbs", CART),
    ])
}

/// The groups of the schema, as the CLI makes them.
fn groups() -> Vec<Group> {
    let files = strings(&[
        "common/v1/common.fbs",
        "shop/v1/order.fbs",
        "shop/v1/cart.fbs",
    ]);
    group_files(&files)
        .into_iter()
        .map(|(dir, files)| Group {
            dir,
            files,
            ..Group::default()
        })
        .collect()
}

/// Compiles the schema in a language and returns the output directory.
fn compiled(lang: &str) -> TempDir {
    let (schema, out) = (schema(), TempDir::new());
    let requests = plan("flatbuffers", lang, &schema.path(), &out.path(), &groups());
    for r in &requests {
        run(r).unwrap();
    }
    if dart_imports_need_fixing("flatbuffers", lang) {
        assert_eq!(fix_dart_imports(&requests).unwrap(), 1);
        assert_eq!(fix_dart_imports(&requests).unwrap(), 0, "once is enough");
    }
    out
}

#[test]
fn rust_is_planned_as_one_run_over_every_file() {
    let got = plan("flatbuffers", "rust", "schema", "out", &groups());
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].out_dir, "out");
    assert_eq!(got[0].flags, ["--rust-module-root-file", "--gen-all"]);
    let files = [
        "common/v1/common.fbs",
        "shop/v1/cart.fbs",
        "shop/v1/order.fbs",
    ];
    assert_eq!(got[0].files, files);
    assert!(plan("flatbuffers", "rust", "schema", "out", &[]).is_empty());
    // capnp and thrift have Rust generators of their own, which this leaves alone.
    assert_eq!(plan("capnp", "rust", "schema", "out", &groups()).len(), 2);
}

#[test]
fn one_rust_module_tree_declares_the_types_of_every_file() {
    if require_tool("flatc").is_none() {
        return;
    }
    let out = compiled("rust");
    let files = tree(&out.path());
    let root = fs::read_to_string(format!("{}/mod.rs", out.path())).unwrap();
    for name in [
        "common/v_1/color",
        "common/v_1/money",
        "shop/v_1/order",
        "shop/v_1/cart",
    ] {
        assert!(files.contains(&format!("{name}_generated.rs")), "{files:?}");
        let module = name.rsplit('/').next().unwrap_or_default();
        assert!(root.contains(&format!("mod {module}_generated;")), "{root}");
    }
    assert_eq!(files.len(), 5, "nothing of the temporary schema: {files:?}");
}

#[test]
fn dart_imports_and_enum_names_reach_the_other_directory() {
    if require_tool("flatc").is_none() {
        return;
    }
    let out = compiled("dart");
    let read = |p: &str| fs::read_to_string(format!("{}/{p}", out.path())).unwrap();
    let order = read("shop/v1/order_shop.v1_generated.dart");
    let import = "import '../../common/v1/common_common.v1_generated.dart' as common_v1;";
    assert!(order.contains(import), "{order}");
    assert!(order.contains("common_v1.Color get color"), "{order}");
    let left: Vec<&str> = order
        .lines()
        .filter(|l| l.contains("common.v1.") && !l.trim_start().starts_with("//"))
        .filter(|l| !l.starts_with("import "))
        .collect();
    assert!(left.is_empty(), "{left:?}");
    assert!(order.contains("See common.v1.Color."), "comments stay");
    // A file that is beside the importer is imported as flatc wrote it.
    let cart = read("shop/v1/cart_shop.v1_generated.dart");
    assert!(
        cart.contains("import './order_shop.v1_generated.dart';"),
        "{cart}"
    );
}
