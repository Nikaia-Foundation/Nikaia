1. **Most turns:** finding why the `assert` on `body_cap` bounded nothing. The walk got only the positional `args`, so a setting (a parameter after `;`) was a name it didn't know. After that, `--bounds-trace 437` showed that each std call result is a fresh number. Second: a whole extra lower-std cycle, because pre-push flagged `walk-version red` after I had already built.
2. **Looked up:** ADR-318 (settings parameters, `ConfigParam`), ADR-269 D5, ADR-prover-found-facts-v1 D4/D8 (`bounding_name_calls`), the WALK_VERSION x.y rule, where the walk takes `args` (`bp_proven_run`, `bp_rules_again`, the field pre-walk), and that `commit.nika` rewrites the staged `LOWERED_DIGEST` itself.
3. **Checks:** `--bounds` and `--bounds-trace` on examples/http (needed). The new test on `$NIKAIA_OLD` and the new binary. tests/compiler filters bounds_, prove_, proved_reasons and settings. clippy, fmt, pre-push, `lower_mine --exe` for the sv_simplex drift. **Wasted:** the first build before raising WALK_VERSION, the `--lib bounds_` unit run (0 tests), and re-running pre-push's two red expectation tests, which fail on HEAD too. **Slip:** I ran `git restore --staged .` instead of unstaging only my files. Nothing else was staged, but it breaks the rule against whole-tree restores.
4. **One change to builder.md:** "a change to `bounds_*.nika` that proves more raises WALK_VERSION y in the same edit, before the first cycle".
5. **What the issue lacked:**
   - `wrong I7`: the decision assumed the guard route reaches the body under `assert(body_cap <= 1 << 40)`. It doesn't: the guard's and the body's `buffer.len()` are separate calls to the walk.
   - `wrong I7`: `1 << 40` is refused as an assert (NK1300). It needs the literal 1099511627776.
   - `broke I5`: there was no `--bounds-trace` of :430 under the assert, which would have shown both problems before building.
   - `knowledge: Ledger and bounds proofs | settings after ';' were not walked parameters before 1f6d1a24.`
6. **Traps for the next builder:**
   - Fact: Ledger and bounds proofs | an assert on a function's precondition must also hold at every caller, so adding one in `request` also needs it in `answer` and `listen` (NK1300 otherwise).
   - Fact: Ledger and bounds proofs | each call of a std method (`buffer.len()`) is a fresh number per call site, so a loop guard's call does not bound the body's call; bind the reading once to carry the fact.
   - Fact: Core | on HEAD 6f7fd7cce, lower-std rewrites lowered/logic/lowered/sv_simplex.rs (`level_vars[level]` checked), which is stale state from HEAD's compiler; leave it uncommitted.
7. **For the next builder in Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | the walk's parameters come from `walked_params(args, config)` in bounds_walk.nika, used by `bp_proven_run`, `bp_rules_again` and the field pre-walk (1f6d1a24, 2026-12-20).
   - Fact: Ledger and bounds proofs | `target/fast/nikaia check --bounds examples/http/src/main.nika` on 1f6d1a24 (2026-12-20): :437's division proved; `(buffer.len() - size) * 1000` and :412/:434 checked.
   - Fact: Ledger and bounds proofs | pre-push on 1f6d1a24's parent (2026-12-20): `a_moving_field_taken_out_of_a_parameter_still_keeps_it` and `let_moved_read_again` already red on HEAD's binary.
