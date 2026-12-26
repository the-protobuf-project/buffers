//! The Wire target on small graphs: the language check, the `wire { }` block, the
//! roots and the JVM packages. The Go package has no tests of its own; these are
//! its behaviours, each stated.

#[path = "wire_support.rs"]
mod support;

use buffers_core::diag::Rule;
use buffers_core::graph::Schema;
use support::*;

#[test]
fn an_unknown_language_is_refused_with_the_supported_ones() {
    let s = schema_with(vec![]);
    for lang in ["go", "Kotlin", "rust"] {
        let want = format!("wire cannot emit \"{lang}\"; supported: kotlin, java, swift");
        assert_eq!(render(&s, lang), Err(want), "{lang}");
    }
}

#[test]
fn the_language_picks_the_block_and_empty_or_schema_is_kotlin() {
    let s = schema_with(vec![]);
    let kotlin = body(&render(&s, "").expect("ok"), 0);
    assert_eq!(kotlin, body(&render(&s, "schema").expect("ok"), 0));
    assert!(kotlin.contains("kotlin {\n    // suspending"), "{kotlin}");
    assert!(kotlin.contains("    rpcRole = \"client\"\n    javaInterop = false\n  }\n}\n"));
    let java = body(&render(&s, "java").expect("ok"), 0);
    assert!(
        java.ends_with("  java {\n    android = false\n  }\n}\n"),
        "{java}"
    );
    let swift = body(&render(&s, "swift").expect("ok"), 0);
    assert!(swift.ends_with("  swift {\n  }\n}\n"), "{swift}");
    assert!(
        !swift.contains("roots(") && !swift.contains("->"),
        "{swift}"
    );
}

#[test]
fn roots_are_services_resources_and_topic_payloads_sorted_with_reasons() {
    let mut s = schema_with(vec![]);
    let (node, _) = some_message(&s);
    let res = resource("x.example.com/Thing");
    s.messages.get_mut(&node).expect("m").resource = Some(res);
    let mut f = file("p", "com.p");
    f.messages = vec![node.clone()];
    f.services = vec![service(
        "p",
        "Zed",
        vec![topic("Tick", "t/\"x", Some(&node), "")],
    )];
    let mut skipped = service("p", "Hidden", vec![]);
    skipped.skip = true;
    let mut other = service("p", "Other", vec![]);
    other.targets = vec!["ros".into()];
    f.services.extend([skipped, other]);
    let s = Schema {
        files: vec![f],
        ..s
    };
    let text = body(&render(&s, "kotlin").expect("ok"), 0);
    let want = format!(
        "  roots(\n    \"{node}\", // payload of topic \"t/\\\"x\"\n    \"p.Zed\", // service\n  )\n"
    );
    assert!(text.contains(&want), "{text}");
}

#[test]
fn a_resource_the_service_did_not_take_gets_the_aip_reason() {
    let mut s = schema_with(vec![]);
    let (node, _) = some_message(&s);
    s.messages.get_mut(&node).expect("m").resource = Some(resource("x.example.com/Thing"));
    let mut f = file("p", "com.p");
    f.messages = vec![node.clone()];
    let s = Schema {
        files: vec![f],
        ..s
    };
    let text = body(&render(&s, "kotlin").expect("ok"), 0);
    assert!(text.contains(&format!(
        "\"{node}\", // AIP-123 resource x.example.com/Thing\n"
    )));
}

#[test]
fn a_proto_package_with_two_jvm_packages_is_reported_and_the_first_is_listed() {
    let s = schema_with(vec![
        file("a", "com.a"),
        file("a", "com.b"),
        file("b", "com.c"),
    ]);
    let ans = render(&s, "java").expect("ok");
    assert_eq!(ans.diags.len(), 1);
    let d = &ans.diags[0];
    assert_eq!((d.rule, d.node.as_str()), (Rule::Lint, "a"));
    assert_eq!(
        d.message,
        "proto package a maps to two JVM packages (com.a and com.b); Wire generates one package per proto package and the last one wins"
    );
    assert_eq!(
        d.hint,
        "set the same (buffers.v1.file).jvm_package on every file of the package"
    );
    let text = body(&ans, 0);
    assert!(
        text.ends_with("//   a -> com.a\n//   b -> com.c\n"),
        "{text}"
    );
}
