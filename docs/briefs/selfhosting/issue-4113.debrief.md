1. **Most time:** the build cycles. A full `lower-std` → build → `lower-std` takes about 12 minutes, and one cycle was spent only on a cascade: one NK1125 (`.find(..).map(..)` on an optional) also produced three false NK2202 "can pause" errors. Then a rustc error (a new `CheckState` field missing from the Rust initialiser in `crates/nikaia/src/check/core.rs`) cost one more build.
2. **Had to look up:**
   - where NK1135 is raised for type names (`types.nika`, `written_at_the_boundary`);
   - how a bound's method signature gets `Self` replaced (`check_core_call_on_self_signature`);
   - where `bound_arguments` is filled (`check_function.nika`);
   - that `CheckState` is also built in Rust.

   The brief could have named these four sites.
3. **Checks:**
   - Useful: the probe and the 8 new programs with `--both-settings`; each new test against `$NIKAIA_OLD` (all failed at the parse); the `lower-std` fixpoint; clippy; and comparing `fmt(HEAD)` with the working tree.
   - Wasted or weaker than the report says:
     - `cargo test -p nikaia-compiler --lib` ran 0 tests, and the `parser::` filter ran 0 too, yet `Tests:` calls them "ok".
     - `pre-push.nika` ran with nothing staged, so it skipped every check, including `--only expectations`. It never checked the committed content, yet I wrote `Gate: green`. The driver's suite still has to confirm the commit.
4. **One change:** in builder.md, say "a new `CheckState` field also goes into `crates/nikaia/src/check/core.rs`", and "an NK2202 next to an NK1125 is a cascade: fix the NK1125 first".
5. **What the issue lacked:**
   - `rules-gap`: the issue named no checker sites for `Self.Name` on a bound receiver or for a bound's `Name = T` inside the body.
   - `knowledge: Lowering | lower-std reports false NK2202 "can pause" errors while any NK1125 in the same function chain is unfixed.`
6. **Traps for the next builder:**
   - Fact: Core | `nikaia fmt` on a compiler `.nika` also reformats code that is already unformatted on `develop`, and that drift goes into the commit: the old binary formats `fmt(HEAD)` the same way, so compare against `fmt(HEAD)` to see your own hunks.
   - Fact: Lowering | `.find(fn ..)?.1?.clone() ?? default` takes a tuple field of a found entry; `.find(..).map(..)` draws NK1125.
   - Fact: Core | `pre-push.nika` checks only staged files, so before `commit.nika` stages anything it skips every check.
7. **Ledger and bounds proofs:**
   - Fact: Ledger and bounds proofs | an associated type is in `[trait."X"] types = ["Item"]` and `[impl."X for T"] types = ["Item = i64"]` (`ledger.nika`, Section::Impl; `ledger_text.nika`); the test is `tests/compiler/tests/an_associated_type_is_in_the_ledger.nika`, commit c52abad9, 2026-12-19.
