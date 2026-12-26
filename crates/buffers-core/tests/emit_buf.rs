//! Ports of the Go `emit` tests.

use buffers_core::emit::Buf;

#[test]
fn block_indents_and_closes() {
    let mut b = Buf::new();
    b.block("struct Sensor {", "}", |b| {
        b.line("name @0 :Text;");
        b.block("group mount {", "}", |b| b.line("x @1 :Float64;"));
    });
    let want = "struct Sensor {\n  name @0 :Text;\n  group mount {\n    x @1 :Float64;\n  }\n}\n";
    assert_eq!(b.as_str(), want);
}

#[test]
fn unbalanced_out_is_clamped_rather_than_panicking() {
    let mut b = Buf::new();
    b.outdent();
    b.outdent();
    b.line("top");
    assert_eq!(b.as_str(), "top\n");
}

#[test]
fn empty_line_carries_no_trailing_whitespace() {
    let mut b = Buf::new();
    b.indent();
    b.line("a");
    b.line("");
    b.line("b");
    for (i, l) in b.as_str().split('\n').enumerate() {
        assert_eq!(l, l.trim_end_matches([' ', '\t']), "line {i}");
    }
    assert_eq!(b.as_str(), "  a\n\n  b\n");
}

#[test]
fn doc_skips_empty_descriptions() {
    let mut b = Buf::new();
    b.doc("#", "");
    b.doc("#", "   \n  ");
    assert_eq!(b.as_str(), "");
    let mut b = Buf::new();
    b.doc("#", "first\n\nthird");
    assert_eq!(b.as_str(), "# first\n#\n# third\n");
}

#[test]
fn bytes_ends_in_exactly_one_newline() {
    for (name, input) in [("none", "a"), ("one", "a\n"), ("several", "a\n\n\n")] {
        let mut b = Buf::new();
        b.raw(input);
        assert_eq!(b.bytes(), b"a\n", "{name}");
    }
}

#[test]
fn custom_indent_unit() {
    let mut b = Buf::with_unit("\t");
    b.block("{", "}", |b| b.line("x"));
    assert_eq!(b.as_str(), "{\n\tx\n}\n");
}

#[test]
fn linef_and_default_unit_are_as_in_go() {
    let mut b = Buf::new();
    b.indent();
    b.linef(format_args!("{} = {}", "a", 1));
    assert_eq!(b.as_str(), "  a = 1\n");
    assert_eq!(Buf::new().bytes(), b"\n");
}
