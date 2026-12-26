1. **Cost:** two build cycles (the first `lower-std` took 4m17s), then a compiler panic found only by my wide probe after the first build, which forced the second. Waiting also cost: pre-push over 10 minutes (cold build in its own slot), clippy 3m21s, the `grammar` test filter over 5 minutes. Undoing the `nikaia fmt` churn in `emit_core_calls.nika` and a `pgrep` wait loop that matched itself (10 minutes) were my own slips.
2. **Looked up:** how a file learns other files' calls (the harvest walk, ADR-304 D6), that each `ParsedView` has its own word table, and where the emitter's cross-file grammar call sits (`emit_core_calls.nika`, about l.2509).
3. **Checks:** `lower-std` with fixpoint, fmt, clippy, warnings, pre-push, 11 Rust tests, 165 + 2 + 2 test programs, and the probe matrix. Wasted: `--filter a_grammar_beside` was probably covered by `--filter grammar`, and my separate warnings run was repeated by pre-push.
4. **One change:** have builder.md ask that a cross-file fix's probe matrix include "one other file, both kinds" and "two other files, one kind each" before the first build; that would have shown the panic a cycle earlier.
5. **Issue:**
   - `wrong I7`: the cause named was one of three; the grammar's file never learnt the other files' kinds, and the emitter's cross-file call always wrote the text parse.
   - `knowledge: Core | A symbol of a file in world.beside is resolved with that view's own text(..), never with world.words.`
6. **Traps:**
   - `Fact: Core | Resolving another file's symbol through world.words can panic with lasso "Key out of bounds" or give a wrong name; use view.text(name).`
   - `Fact: Core | Do not run nikaia fmt on emit_core_calls.nika: its committed copy is unformatted and about 1600 unrelated diff lines appear (2026-12-24, a22908b3).`
   - `Fact: Core | A wait loop on pgrep -f TEXT matches its own shell and never ends; use tail --pid=PID -f /dev/null.`
7. **Next builder, grammars across files:**
   - `Fact: Grammars across files | Key places: check_core_grammar_entered_beside (check_core_pilot.nika), check_program_grammars_beside (check_program.nika), the cross-file branch in emit_core_calls.nika.`
   - `Fact: Grammars across files | Measure with nikaia test --both-settings --project tests/compiler --filter grammar: 165 programs, all ok (2026-12-24, f2e8f2e2).`
   - `Fact: Grammars across files | Still open: a for over a non-pub @stream entry from another file, and a function with a first parameter named input that calls a grammar, both end in NK1343 (2026-12-24, f2e8f2e2).`
