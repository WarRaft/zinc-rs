use super::*;

#[test]
fn blocks_and_what_enter_closes() {
    let src = "library A {\n    function f() {\n        if (x) {\n        \n    }\n}\n";
    let b = blocks(src);
    assert_eq!(b.iter().map(|b| (b.line, b.end)).collect::<Vec<_>>(), [(1, None), (2, Some(6)), (3, Some(5))]);
    // The if took f's `}`: f's left open, so the if gets its own.
    assert_eq!(close_after(&blocks(src), 3).and_then(|c| c.closer), Some("}"));
    assert_eq!(close_after(&blocks("function f() {\n}\n"), 1), None);
}
