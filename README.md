# zinc-rs

Parser, linter, highlighter and formatter for Zinc, vJASS's C-like
dialect (Vexorian's, compiled by JassHelper). Built like
[jass-rs](../jass-rs) on [parser-rs](../parser-rs) (its "Principles").
Also the parser of Zinc embedded in vJASS `.j` files.

## At a glance

- **Code:** `src/lexer.rs` (`tokenize_at`), `parser.rs` (`parse`,
  `parse_at`), `ast.rs` (`Stmt::ForC` …), `lint.rs`, `semantic.rs`
  (`semantic_tokens_at`, `semantic_tokens_and_symbols_at`, `symbols`),
  `format.rs` (`format`, `indents_at`), `query.rs`, `html.rs`,
  `printer.rs`, `main.rs`.
- **Build / test:** `cargo test`; `UPDATE_SNAPSHOTS=1 cargo test --test
  html_snapshot`.
- **CLI:** `cargo run -- file.zn` (lint); `--ast`, `--dot`, `--html`.
- **Language:** JassHelper manual's Zinc section
  ([../JassHelper-manual](../JassHelper-manual); check it before lowering
  a feature). Zinc keeps vJASS semantics and compiles to JASS, so JASS's
  types, natives and limits apply.
- **Lint config:** [wc3-rs README](../wc3-rs/README.md#lint).

## Rules

- **Precedence is JASS's, not C's:** `&&` binds looser than `||` (`false
  && true || true` is `false && (true || true)`).
- **`//! zinc` / `//! endzinc` are comments:** a `.zn` file parses the
  same with or without them. jass-rs (`Dialect::VJass`) cuts each block
  out and calls `parse_at(src, first_line)`; positions come back
  file-absolute. Local scopes are numbered from `first_scope` and the next
  number is returned, so embedded Zinc doesn't collide with the host's.
- **Global scope (our extension):** outside any library the file reads as
  one more library body (variables, functions, structs, interfaces,
  modules, `type`s), mixed with libraries, names checked for duplicates
  across it — in `//! zinc` blocks too. `private`/`public` there warn
  ("has no effect outside a library"). Statements there are parsed and
  highlighted in full, then lint errors "move it into a function" (as JASS
  at the top level, jass-rs README).
- **C-style `for`** (JassHelper 0.A.2.7, commas 0.A.2.A): with a `;` in its
  parentheses — `for (x = 0, y = 0; x < n; x += 1, y += x)` — assignments
  or calls once, then while the condition holds the body, then the steps.
  Assignments chain with commas: `u = null, uu = null;`.
- **No name or type checking:** unknown names, wrong argument types,
  visibility aren't reported (symbols feed the editor's index). Modifiers
  are accepted syntactically, not checked for placement (`readonly` on a
  library global).
- **Formatting only moves lines** (`parser_rs::format::braces`): a level
  per bracket, `}` where its block opened, a continuing statement (`if
  (x)` with its statement on the next line) one deeper; `indents_at`
  formats a `//! zinc` block at its directives' level.

## Quick fixes

`fix::actions(src, from, to)`: the editor's light bulb, `parser_rs::quickfix`'s with this crate's tree and lint: an empty `else`, an unused local, `private`/`public` outside a library whose value is a literal or a name, removed with its line.

## Status

Not yet: `$1F` hex, `1.` / `.5` reals (same as jass-rs).


## Blocks

`blocks::blocks(src)`: Zinc's blocks (`parser_rs::blocks::Block`) by its
tokens, its `{ }`: the editor's folds and declarations' ends come from
them. `blocks::close_after(src, line)`: what a line broken after `line`
closes (a `{` left open: its `}`).

## Reference: language summary

- Statements end with `;`, blocks `{ }`, comments `//` `/* */`; literals
  as JASS. No `set`/`call`/`local`. `&& || !` replace `and or not`; `->`
  return type; `+= -= *= /=`.
- **Libraries:** `library X requires A, optional B { }` (`needs`/`uses`
  too); members **private by default**, `public` alone or as a `public {
  }` group; `onInit` runs at map init.
- **Variables** (globals, fields, locals alike): `integer a = 1, b;`,
  `constant real PI = 3.14;` (must initialize), `integer arr[];`,
  `sized[100]`, `grid[10][10]` (emulated), `thistype node;`.
- **Functions:** `function F(integer a) -> integer { }`; none returns
  nothing; `function Name` references; anonymous `function(params) ->
  type { }`.
- **Structs:** `struct S[8190] extends array { }`; members public by
  default; `static`, `readonly`, `delegate`, `module M;`, `optional module
  M;`, `stub method`, `method operator []`, `[]=`, `x=`, `<`; `interface`,
  `module`, `type IntList extends integer[16];`.
- **Statements:** `if (c) s [else s]`, `static if (CONST) { }`, `while (c)
  s`, `do { } while (c);`, `for (0 <= i < n)` / `for (n > i >= 0)` (the
  counter declared before; `<`/`<=` up, `>`/`>=` down), C `for`, `break;`,
  `return [e];`, `debug s`. Conditions need parentheses.
- **Precedence** (low → high): `&&`; `||`; `==` `!=`; `<` `>` `<=` `>=`;
  `+` `-`; `*` `/` `%`; unary `-` `!`; postfix `.m` `[i]` `(args)`.

## Reference: lint and symbols

- **Errors:** duplicate libraries, library members, global-scope
  declarations, struct members, locals (incl. shadowing parameters);
  `break` outside a loop; statements outside a function.
- **Warnings:** `private`/`public` in the global scope; unused locals;
  `while (true)` / `do … while (true)` without `break`/`return`; empty
  `if`/`else`; missing `return` in a `-> type` function. Anonymous
  functions are checked as their own.

| names | scope |
|---|---|
| library names (declared, in `requires`) | project |
| library members | **private by default**: their library (`Local(n)`); `public` makes them project-wide |
| declared outside a library | project |
| struct fields, methods, any name after `.` | `Member`: by name (no type inference) |
| parameters, locals (anonymous functions too) | their function (`Local(n)`) |

A library's private member may be used before its declaration (resolved
after the file is read). Primitives and `extends array`'s `array` aren't
symbols. Symbols come from the highlighting classifier in one pass, so
they work on half-typed code.
