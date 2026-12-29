//! The eRPC target: what stops a run, what is left out with a warning, and the shapes
//! that the recorded case of `kiln plugin test` (testdata/calls-erpc) does not have.

mod model;

use buffers_core::graph::Options;
use buffers_core::provenance::Info;
use buffers_core::targets::{Answer, Request, Target};
use model::inline::build_of;
use std::path::Path;

/// Renders one proto of a package `p.v1` with this body.
fn answer(body: &str) -> Result<Answer, String> {
    let head = "syntax = \"proto3\";\npackage p.v1;\nimport \"buffers/v1/annotations.proto\";\n";
    // The options of today: those of the baseline are from before `erpc_id`.
    let options = "../../protobuf/buffers/v1/rpc.proto";
    let options = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(options))
        .unwrap_or_else(|e| panic!("{options}: {e}"));
    let schema = build_of(
        &[("p/v1/p.proto", &format!("{head}{body}"))],
        &[("buffers/v1/rpc.proto", &options)],
        &Options::default(),
    )?;
    Target::Erpc.render(&Request {
        schema: &schema,
        info: &Info::default(),
        languages: &[],
        go_module: "",
        lang: "",
    })
}

/// A service with an id and these methods.
fn service(name: &str, id: i32, methods: &str) -> String {
    format!("service {name} {{\n option (buffers.v1.service).erpc_id = {id};\n {methods}\n}}\n")
}

/// The text below the header, and the warnings as `NODE: MESSAGE`.
fn of(body: &str) -> (String, Vec<String>) {
    let got = answer(body).unwrap_or_else(|e| panic!("{e}"));
    let text = got.files.first().map_or("", |f| f.content.as_str());
    let text = text.split_once("program services\n").map_or("", |t| t.1);
    let diags = got.diags.iter();
    (
        text.to_string(),
        diags
            .map(|d| format!("{}: {}", d.node, d.message))
            .collect(),
    )
}

/// The error of a run that must stop.
fn stops(body: &str) -> String {
    answer(body)
        .err()
        .unwrap_or_else(|| panic!("it did not stop"))
}

const M: &str = "message M { int32 a = 1; }\n";
const CALL: &str = "rpc Call(M) returns (M);";

#[test]
fn a_service_needs_an_id_of_its_own_that_fits_one_byte() {
    let none = stops(&format!("{M}service A {{ {CALL} }}"));
    assert!(
        none.starts_with("erpc: p.v1.A has no erpc_id; set option (buffers.v1.service).erpc_id"),
        "{none}"
    );
    for id in [-1, 256] {
        let text = stops(&format!("{M}{}", service("A", id, CALL)));
        assert!(
            text.starts_with(&format!("erpc: p.v1.A has erpc_id {id};")),
            "{text}"
        );
    }
    let (a, b) = (service("A", 255, CALL), service("B", 255, CALL));
    let text = stops(&format!("{M}{a}{b}"));
    assert!(
        text.starts_with("erpc: p.v1.A and p.v1.B both have erpc_id 255;"),
        "{text}"
    );
}

#[test]
fn a_method_keeps_its_id_when_one_before_it_is_left_out() {
    let methods = "rpc Gone(M) returns (M) { option (buffers.v1.method).skip = true; }\n rpc Flow(stream M) returns (M);\n rpc Call(M) returns (M);";
    let (text, diags) = of(&format!("{M}{}", service("A", 1, methods)));
    assert!(
        text.contains("  @id(3)\n  p_v1_A_Call(in p_v1_M req, out p_v1_M resp) -> int32;\n"),
        "{text}"
    );
    assert!(!text.contains("Gone") && !text.contains("Flow"), "{text}");
    assert_eq!(
        diags,
        [
            "p.v1.A.Flow: Flow is a stream, and an eRPC call has one request and one response, so the method is left out"
        ]
    );
}

#[test]
fn a_method_past_slot_254_does_not_fit() {
    let pinned =
        |n: i32| format!("rpc Call(M) returns (M) {{ option (buffers.v1.method).ordinal = {n}; }}");
    let (text, _) = of(&format!("{M}{}", service("A", 1, &pinned(254))));
    assert!(text.contains("@id(255)\n"), "{text}");
    let text = stops(&format!("{M}{}", service("A", 1, &pinned(255))));
    assert!(
        text.starts_with("erpc: p.v1.A.Call is in slot 255 of buffers.lock"),
        "{text}"
    );
}

#[test]
fn a_message_that_holds_itself_stops_the_run_and_names_the_way() {
    let types = "message M { N n = 1; }\nmessage N { map<string, M> all = 1; }\n";
    let text = stops(&format!("{types}{}", service("A", 1, CALL)));
    assert!(
        text.starts_with(
            "erpc: p.v1.A.Call uses a message that holds itself (p.v1.M > p.v1.N > p.v1.M)"
        ),
        "{text}"
    );
    let cut = "message M { N n = 1; }\nmessage N { map<string, M> all = 1 [(buffers.v1.field).skip = true]; int32 b = 2; }\n";
    assert!(of(&format!("{cut}{}", service("A", 1, CALL))).1.is_empty());
}

#[test]
fn two_nodes_of_one_name_stop_the_run() {
    let types = "message M { M_a x = 1; a y = 2; message a { int32 i = 1; } }\nmessage M_a { int32 i = 1; }\n";
    let text = stops(&format!("{types}{}", service("A", 1, CALL)));
    assert!(text.contains("are both named p_v1_M_a in eRPC"), "{text}");
}

#[test]
fn a_type_that_is_left_out_takes_its_fields_and_methods_along() {
    let types = "message M { int32 a = 1; Off off = 2; repeated Empty none = 3; }\nmessage Empty {}\nmessage Off { option (buffers.v1.message).targets = \"ros\"; int32 a = 1; }\n";
    let methods = format!("{CALL} rpc Lost(Off) returns (M);");
    let (text, diags) = of(&format!("{types}{}", service("A", 1, &methods)));
    assert!(text.contains("struct p_v1_M {\n  int32 a;\n}\n"), "{text}");
    assert_eq!(
        diags,
        [
            "p.v1.A.Lost: Lost uses p.v1.Off, which is left out of eRPC, so the method is left out",
            "p.v1.M.off: its type p.v1.Off is left out of eRPC, so the field is left out too",
            "p.v1.M.none: p.v1.Empty has no field, and eRPC has no empty struct, so the list is left out",
        ]
    );
}

#[test]
fn a_oneof_of_empty_messages_is_the_enum_alone() {
    let types = "message M { oneof o { E on = 1; E off = 2; } }\nmessage E {}\n";
    let (text, _) = of(&format!("{types}{}", service("A", 1, CALL)));
    assert!(
        text.contains("struct p_v1_M {\n  p_v1_M_o_case o_case;\n}\n"),
        "{text}"
    );
}

#[test]
fn a_run_without_a_service_writes_nothing_and_says_so() {
    let (text, diags) = of(M);
    assert_eq!(text, "");
    assert_eq!(
        diags,
        ["p/v1/p.proto: no service is sent to eRPC, so no file is written"]
    );
}
