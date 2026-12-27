1. Waiting cost the most: four build and `lower-std` cycles of about 5 to 10 minutes each, two pre-push runs of over 7 minutes, and about 20 minutes of filtered tests. One cycle came from marking bracket reads too broadly. Another came from probing the alias, later `??`, `match` and `if` shapes only after the second build.
2. I had to look up where the `let` types a read past a jump (`check_core_stmt_let`, `viewed_past_a_jump`), what `lent_text_params` does, and where the emitter wraps a value inside its `Some(`.
3. I ran `check` over scripts, examples and packages, ten test filters, `it` tests, clippy, `unproved`, and pre-push twice. The first filter run was wasted (I killed it to rebuild), and so was the first `check`/clippy round, repeated after that rebuild.
4. In `builder.md`, have the probe matrix for a view or typing defect cross every spelling of the read with "used in place" and "bound to a name, then returned". That would have saved one full cycle.
5. What the issue lacked:
   - `broke I7`: the traced cause named only `check_core_stmt_put_in`; the `let` typing the text as a `String` was the wider cause, and `push`, `return v` and `let w: ref String = v` failed by it too.
   - `knowledge: Checker and views | text bound by xs[i] or a for walk is typed ref String but is a &String below, so a list of it bound to a name was NK1343 before 4a605933e7.`
6. Traps:
   - Fact: Checker and views | A list literal handed back directly hides a `&String` against `&str` mismatch, because rustc coerces it there; probe `let l = [v]` and then `return l` as well.
   - Fact: Lowering and lower-std | A wrap around one value belongs in `emit_expr_as_written_open` (`emit_expr.nika`), inside the `Some(` that `emit_expr` writes, but a narrowed `T?` name bypasses it through `emit_expr_narrowed`.
   - Fact: Checker and views | A change to `contains` or to list comparison also needs the `tests/compiler` filter `path`, since text asked of a `Vec[fs::Path]` goes through `check_core_ops_contained_parts`.
7. For the next builder in this area:
   - Fact: Checker and views | Reads past a jump are recognised by `check_core_stmt_references` (`check_core_stmt.nika`); names of text that is a `&String` below are in `flow.text_references` and `flow.lent_text_params`, and `facts.lent_text_parts` makes the emitter lend them as `str` (4a605933e7, 2026-12-26).
