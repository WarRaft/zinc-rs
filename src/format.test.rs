use super::*;
use parser_rs::apply_edits;

fn fmt(src: &str) -> String {
    apply_edits(src, &format(src, "    ", 1..=usize::MAX))
}

#[test]
fn indents_a_library() {
    let src = "\
library A requires B
{
integer x = 0;
  struct S {
          method m() -> integer {
if (x > 0)
return 1;
else {
x += 1;
}
for (0 <= i < 10) { x += i; }
            return 0;
     }
  }
function onInit()
{
    /* note
       here */
}
}
";
    let want = "\
library A requires B
{
    integer x = 0;
    struct S {
        method m() -> integer {
            if (x > 0)
                return 1;
            else {
                x += 1;
            }
            for (0 <= i < 10) { x += i; }
            return 0;
        }
    }
    function onInit()
    {
        /* note
           here */
    }
}
";
    assert_eq!(fmt(src), want);
}

#[test]
fn a_call_going_on_is_one_deeper() {
    let src = "function f() {\nTimerStart(t, 1.0, false,\nfunction() {\nx = 1;\n});\n}\n";
    assert_eq!(
        fmt(src),
        "function f() {\n    TimerStart(t, 1.0, false,\n        function() {\n            x = 1;\n        });\n}\n"
    );
}

#[test]
fn indents_at_a_base_from_a_line() {
    // A block starting on line 5, two levels deep.
    assert_eq!(
        indents_at("{\nx;\n}\n", 5, 2),
        vec![Indent::Level(2), Indent::Level(3), Indent::Level(2), Indent::Level(2)]
    );
}
