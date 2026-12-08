use super::*;

fn fixed(src: &str, line: usize) -> Vec<(&'static str, String)> {
    actions(src, line, line).into_iter().map(|a| (a.name, parser_rs::apply_edits(src, &a.edits))).collect()
}

#[test]
fn an_empty_else_goes() {
    let src = "library L {\n    function F() {\n        if (true) { F(); } else {}\n        if (true) {\n            F();\n        }\n        else {\n        }\n    }\n}\n";
    assert_eq!(fixed(src, 3), vec![("empty-else", src.replace(" else {}", ""))]);
    assert_eq!(fixed(src, 7), vec![("empty-else", src.replace("}\n        else {\n        }", "}"))]);
    // With a comment in it, it stays.
    assert!(fixed(&src.replace("else {}", "else { /* later */ }"), 3).is_empty());
}

#[test]
fn an_unused_local_goes_with_its_line_when_making_it_does_nothing() {
    let src = "library L {\n    function F() -> integer {\n        integer a = 1;\n        integer b = F();\n        real c;\n        return 0;\n    }\n}\n";
    assert_eq!(fixed(src, 3), vec![("unused-local", src.replace("        integer a = 1;\n", ""))]);
    assert!(fixed(src, 4).is_empty());
    assert_eq!(fixed(src, 5), vec![("unused-local", src.replace("        real c;\n", ""))]);
}

#[test]
fn a_modifier_outside_a_library_goes() {
    let src = "private function G() {}\nlibrary L { private function H() {} }\n";
    assert_eq!(fixed(src, 1), vec![("useless-modifier", src.replacen("private ", "", 1))]);
    assert!(fixed(src, 2).is_empty());
}
