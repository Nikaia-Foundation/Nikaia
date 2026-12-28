1. **Most time:** the build cycles. Each `lower-std` re-proves std after a `bounds_*.nika` change (about 6 and 9 minutes). The first cycle was lost to one slip: `.clone()` on a `ref String?` drew NK1125. Before that, `nikaia fmt` rewrote hundreds of lines of the existing `bounds_*` files, so I had to rebuild my edits from HEAD with a script. The no-proof-lost comparison then took about 16 minutes.
2. **Looked up:**
   - Whether an NK code block was reserved for this issue. None was, in the brief or in `docs/supervisor.md`.
   - Where `rules_candidates` decides that a package is a program (`a_program`: a `main` in the file or a beside file).
   - How to test a library: every `tests/compiler/tests` program has a `main`, so I copied the spawn pattern of `a_library_trait_with_no_impl_runs`.
3. **Checks:**
   - Useful: the probe on HEAD and after the change; the new test in both settings; the old binary on the probe (fails before); `check --bounds src/libraries.nika` compared byte for byte, old against new (315 files); clippy on both crates; pre-push.
   - Wasted: `cargo test --lib bounds`, which matched 0 tests. Running `nikaia fmt` on the `bounds_*` files cost a redo.
4. **Change that would have saved the most:** the brief should give the reserved NK code, or say outright that item 2 waits for one, so the run is planned as partial from turn 1.
5. **What the issue lacked:**
   - The NK code for item 2: `rules-gap` (no rule makes an issue that orders a new code hold the reserved code).
   - The library test form: `knowledge: Core | every tests/compiler test program has a main, so a library-only behaviour is tested by a program that writes a package into fs::scratch() and spawns the binary, like a_library_trait_with_no_impl_runs`.
6. Traps the next builder will meet:
   - `Fact: Core | nikaia fmt rewrites HEAD's bounds_rules.nika (761 diff lines) and bounds_proven/report (about 55 each), so edit those files without running fmt, or the diff buries the change.`
   - `Fact: Lowering | a ref String? cannot be .clone()d (NK1125); take the nullable by value and return it.`
7. Facts for the work area:
   - `Fact: Ledger and bounds proofs | a pub field of a pub type is a rule candidate only in a program (a_program in rules_candidates, bounds_rules.nika:154-183); the --bounds report's opened walk is proven_opened in crates/nikaia/src/bounds.rs.`
   - `Fact: Ledger and bounds proofs | no-proof-lost check: check --bounds src/libraries.nika in crates/nikaia-compiler covers 315 files in about 8 min per binary; old and new output identical, 2026-12-18, commit 6672434b.`
   - `Fact: Ledger and bounds proofs | a lower-std after a bounds_*.nika change took 5m55s (stopped on an error) and 8m39s for the full two-pass cycle, 2026-12-18, base f97f5a74b.`
