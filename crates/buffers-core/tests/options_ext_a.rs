//! One test for each buffers.v1 extension number, on the IR that kiln makes of
//! the protos of the baseline case options: 53000 to 53003.

#[path = "options_support.rs"]
mod support;

use buffers_core::options::{
    AnnotationReader, FieldAnnotations, FileAnnotations, IntWidth, Layout, MessageAnnotations,
    Reader,
};
use support::*;

const F: &str = "probe/opt/v1/opt.proto";

#[test]
fn ext_53000_file() {
    let d = baseline_document();
    let got = Reader.read_file(&file(&d, F).node.options).unwrap();
    assert_eq!(got.namespace, "opt.ns");
    assert_eq!(got.capnp_id, 1311768467294899695);
    assert_eq!(got.ros_package, "opt_pkg");
    assert_eq!(got.jvm_package, "com.opt");
    assert_eq!(got.identifier, "OPTF");
    assert_eq!(got.extension, "opt");
    assert_eq!(got.includes, ["other.fbs", "more.fbs"]);
    let svc = Reader
        .read_file(&file(&d, "probe/opt/v1/svc.proto").node.options)
        .unwrap();
    assert_eq!(
        svc,
        FileAnnotations {
            ros_package: "opt_pkg".into(),
            ..Default::default()
        }
    );
}

#[test]
fn ext_53001_message() {
    let d = baseline_document();
    let f = file(&d, F);
    let read = |m: &str| Reader.read_message(&msg(f, m).node.options).unwrap();
    let pt = read("probe.opt.v1.Pt");
    assert_eq!(
        (pt.layout, pt.capnp_id, pt.original_order),
        (Layout::Struct, 1311768467294899696, true)
    );
    let root = read("probe.opt.v1.Root");
    assert_eq!((root.layout, root.fbs_root), (Layout::Table, true));
    assert_eq!(root.targets, ["flatbuffers", "capnp"]);
    assert!(read("probe.opt.v1.Skipped").skip);
    let typed = read("probe.opt.v1.Typed");
    assert_eq!(
        (typed.ros_name.as_str(), typed.targets.as_slice()),
        ("std_msgs/String", ["ros".to_string()].as_slice())
    );
    assert_eq!(read("probe.opt.v1.Pt").targets, Vec::<String>::new());
    let svc = file(&d, "probe/opt/v1/svc.proto");
    assert_eq!(
        Reader
            .read_message(&msg(svc, "probe.opt.v1.In").node.options)
            .unwrap(),
        MessageAnnotations::default()
    );
}

#[test]
fn ext_53002_field() {
    let d = baseline_document();
    let f = file(&d, F);
    let read = |n: &str| {
        Reader
            .read_field(&field(f, "probe.opt.v1.Root", n).node.options)
            .unwrap()
    };
    assert_eq!(
        Reader
            .read_field(&field(f, "probe.opt.v1.Pt", "y").node.options)
            .unwrap()
            .ordinal,
        5
    );
    let id = read("id");
    assert_eq!((id.key, id.max_len), (true, 16));
    let samples = read("samples");
    assert_eq!((samples.fixed_len, samples.shared), (4, true));
    let name = read("name");
    assert_eq!((name.max_len, name.ros_default.as_str()), (32, "unnamed"));
    assert!(read("hidden").skip);
    assert_eq!(read("grouped").capnp_group, "g1");
    assert_eq!(read("only_fb").targets, ["flatbuffers"]);
    assert_eq!(read("pinned").ordinal, 12);
    assert_eq!(read("ints").max_len, 8);
    assert_eq!(read("blob").max_len, 64);
    assert_eq!(read("pt"), FieldAnnotations::default());
}

#[test]
fn ext_53003_enumeration() {
    let d = baseline_document();
    let f = file(&d, F);
    let read = |n: &str| Reader.read_enum(&enum_(f, n).node.options).unwrap();
    assert_eq!(read("probe.opt.v1.Level").underlying, IntWidth::Uint8);
    let flags = read("probe.opt.v1.Flags");
    assert_eq!(
        (flags.underlying, flags.bit_flags),
        (IntWidth::Uint16, true)
    );
    assert!(read("probe.opt.v1.Skipme").skip);
    assert_eq!(read("probe.opt.v1.Widths").underlying, IntWidth::Int64);
}
