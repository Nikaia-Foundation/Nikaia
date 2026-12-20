1. **What cost the most:** setting a node's id inside a match arm. Writing to a bound Copy `id` changes only the arm's copy, by design (#730), so I had to rebuild every Expr variant. The rebuild then hit NK1343 on shorthand fields. Finding that, fixing it in `emit_holes_read_in`, and lowering once with `value: value` so the fixed binary could be built took two full cycles. The Rust build failure showed up late because the first `lower-std` (old binary) passed cleanly.
2. **What I looked up that the brief could have handed me:**
   - NK1131 on giving away a whole `mut` param, with `.clone()` as the way out (ADR-views-v5 D21).
   - The Copy-binding rule (#730, `changed_copies`) and NK1173's "rebuild in the arm" help.
   - That `NodeId::default()` takes no fresh id, while Rust's `wrapped` used two fresh ids.
   - Where the asset tests live: the `it` modules `compile_time_reads`/`build_time`, not programs.
3. **Checks run:**
   - Useful: the cycle twice, the `it` modules `text_tiers::`, `expr_ids::`, `compile_time_reads::` and `build_time::`, the five test programs under both settings, the lib modules, clippy, `nikaia fmt`/`cargo fmt`.
   - Wasted: `pre-push.nika`. I ran it after the commit, with nothing staged, so it skipped every check and verified nothing. The QA gate should not count it.
   - Weak: the new comptime test passes on the old compiler too, so it guards the move but proves no fix.
4. **One change to builder.md:** "run `pre-push.nika` after `commit.nika --dry-run`, while the files are staged, not after the commit" (or have `commit.nika` run it itself).
5. **What the issue lacked:**
   - `knowledge: Patterns | setting one field of an enum value in place means rebuilding the variant from the parts the arm took; a bound Copy part is a copy (#730)`.
   - `rules-gap`: the issue never said that `beside_fields`/`refine_with` have three more Rust callers (`modules.rs`, `migrate.rs`, `sysroot.rs`), so item 4's "only refine/refine_package" cannot hold without moving those callers too.
   - `broke I5`: "ids keep their order" gave no probe or test that shows the order, so I checked parity by reading the Rust.
6. **Traps the next builder will meet:**
   - `Fact: Lowering | a fix in the emitter that your own new .nika needs cannot be lowered by the old binary; build once with a form the old binary takes, then restore it and run the cycle again (the fixpoint).`
   - `Fact: Core | nikaia fmt on a touched compiler .nika can rewrite many lines nobody changed (type_rules.nika: 155 lines on 2026-12-19); those hunks go into your commit.`
   - `Fact: Core | it build_time::a_question_about_the_value_is_answered is red since d6e9a1c60 (an NK1383 warning against a findings().is_empty() assert).`
7. `Fact: none`
