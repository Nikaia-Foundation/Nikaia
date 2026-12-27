1. **Most turns:** the side effects of the plain `(&xs[i])` read. Clippy found 937 `deref_addrof` errors in the lowered std. rustc's `unused_parens` warning reached programs' users and failed three tests. I had to update eight Rust `it` modules and four `tests/compiler` expectations. A cycle ran each time, about 10 minutes.
2. **Looked up myself:**
   - how the program profile is built (program at opt-level 0, std at 3, overflow checks on), from project.rs;
   - that `List` Derefs to a slice;
   - that rustc's `unconditional_panic` lint refuses a constant past a fixed array's end;
   - that `check_index`'s offset maps to rustc's panic location;
   - which checker facts name a list's base (`list_indices`, `array_lengths`).
3. **Checks:**
   - Useful: the lower-std and build cycles, the touched `tests/compiler` tests with `--both-settings`, 8 `it` modules, clippy, the `index` filter sample, and the new test against the old binary.
   - Partly wasted: the `list` and `read` filter samples run before the `unused_parens` fix, since they only showed the same warning again.
   - Wasted: one rerun of a flaky test.
4. **Change:** builder.md or the brief should say that a change to the emitted form needs a probe of one lowered program with `-D warnings`, under both rustc lints and clippy, before the first cycle. That would have shown `unused_parens` and `deref_addrof` in one step.
5. **What the issue lacked:**
   - `knowledge: Lowering | rustc's unused_parens and clippy's deref_addrof fire on emitted (&xs[i]); programs reach users' warnings, the lowered std is clippy-gated.`
   - `knowledge: Measuring | a program is built at opt-level 0 with overflow checks and std at opt-level 3, so a helper's cost shows only at 0.`
   - `rules-gap`: the issue did not say whether a *replace* that needs a type fact the emitter lacks counts as filed or blocked.
6. Traps for the next builder:
   - Fact: Lowering | A new emitted bracket form needs `unused_parens` allowed in emit_program's and project_batch's crate-root line, and grammar_lowering.rs expects that header.
   - Fact: Lowering | Fixed arrays must keep `index::get`: rustc's `unconditional_panic` refuses a plain constant index past their end.
7. For the next builder in Measuring:
   - Fact: Measuring | docs/generated-code.md holds every emitter helper's count and callgrind cost at opt-level 0 and 3 (2026-12-13, 8909e604).
   - Fact: Measuring | A list read costs 89 Ir with `index::get` and 59 Ir with `(&l[at(i)])` at opt-level 0, and 10 Ir either way at 3 (2026-12-13, 3b5445b1).
   - Fact: Measuring | At opt-level 0, `index::set` costs +14 to +16 Ir, `index::or` +10 to +16, `num::value` +12 and `as_text` +8 over the plain form (2026-12-13, 8909e604).
