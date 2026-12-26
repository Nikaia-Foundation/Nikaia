1. **Cost:** waiting, not searching. There were two compiler cycles, each with a `pre-push` run of 990 expectation tests. One foreground test call also hit the 600 s limit because I chained three `--both-settings` filters in it.
2. **Looked up:** where `.copied()` is written (`copied_walks`, `emit_core_calls.nika`), how open numbers are tracked (`open_items_of`, `check_numbers4.nika`), and how `leaves` differs from `jumps` (`check_shapes.nika`).
3. **Checks:** 45 or so probe shapes, the two new tests on the old and new binaries, the filters `jump`, `past_a`, `coalesce` and `fallback`, clippy, the `lower-std` fixpoint, and `pre-push` twice. Wasted: the first clippy run (its output was cut by `head`, so I ran it again), the map-literal probes (no such syntax), and the `xs[k] ??` probes on lists (refused by design).
4. **Brief change:** say that `pre-push` and `--both-settings` filter runs go in the background from the start. Also, probing the `{ return false }` twin of `Vec()` before the first build would have saved part of a cycle.
5. **Issue lacked:**
   - `wrong I7`: the comment blames a missing copy, but for list literals the element was read out twice, `.copied()` and then `num::value`.
   - `wrong I7`: the comment's file lines (`check_core_ops.nika:789`, `emit_core_flow.nika:744`) are out of date.
   - `knowledge: Checker and views | A list's get is copied by the fact copied_walks (.copied()), a map's or bracket read past a jump by copied_jump_reads (num::value).`
6. **Traps:**
   - `Fact: Checker and views | nikaia_std::num::value around a number whose type rustc has not settled fails as "can't compare ! with i32", because its result is an associated type.`
   - `Fact: Checker and views | state.jumps is false for a block that ends in a jump (?? { return x }); state.leaves covers both, so probe both forms of a ?? rule.`
   - `Fact: Core | Lists have no map-literal twin: ["a": 1] does not parse, so a map probe needs collections::HashMap() and insert.`
7. **Next builder:**
   - `Fact: Checker and views | An untyped HashMap() filled by insert still ends in NK1343 for m.get(k) ?? return compared with a number (2026-12-22, 86dcdd73); start at check_core_ops_coalesce.`
