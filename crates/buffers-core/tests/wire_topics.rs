//! The Wire target's topic constants on small graphs: order, names, the package
//! path of the file and the case of no topics.

#[path = "wire_support.rs"]
mod support;

use buffers_core::graph::Schema;
use support::*;

#[test]
fn topics_are_sorted_by_topic_and_written_under_the_package_path() {
    let s = schema_with(vec![]);
    let (node, name) = some_message(&s);
    let mut f = file("p", "com.acme.v1");
    let mut hidden = topic("Hidden", "a/hidden", None, "");
    hidden.skip = true;
    f.services = vec![service(
        "p",
        "S",
        vec![
            topic("TickTock", "z/tick", Some(&node), "First line.\nSecond."),
            topic("Bare", "b/bare", None, ""),
            hidden,
        ],
    )];
    let s = Schema {
        files: vec![f],
        ..s
    };
    let ans = render(&s, "kotlin").expect("ok");
    let names: Vec<&str> = ans.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(names, ["wire.gradle.kts", "com/acme/v1/Topics.kt"]);
    let kt = body(&ans, 1);
    let want = format!(
        "/**\n * Topics published by the services in this schema.\n *\n * The binding between a topic name and the message carried on it exists nowhere\n * in the generated protobuf types, so subscribing otherwise means retyping a\n * string literal that nothing checks. [type] is the message a subscriber should\n * decode with.\n */\nobject Topics {{\n  /** Carries [Unit]. */\n  const val BARE: String = \"b/bare\"\n\n  /** First line. Carries [com.acme.v1.{name}]. */\n  const val TICK_TOCK: String = \"z/tick\"\n}}\n"
    );
    assert!(
        ans.files[1]
            .content
            .contains("\npackage com.acme.v1\n\n/**")
    );
    assert!(kt.ends_with(&want), "{kt}");
}

#[test]
fn no_topics_means_no_topics_file() {
    let s = schema_with(vec![file("a", "com.a")]);
    assert_eq!(render(&s, "kotlin").expect("ok").files.len(), 1);
}
