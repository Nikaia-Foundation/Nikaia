1. **Most time:** the two lower-std/build cycles and the pre-push run (about 10 to 15 minutes each). The first cycle was needed. The second came only because I added the help-text fix after seeing the first output; one more probe before building would have saved it. Getting the issue's probe to run also cost about 5 turns: `List` and `use shapes::Area` are both refused.
2. **Looked up:**
   - Which function does the call-site bound check: `answers_for` in check_decls.nika.
   - That the description reader parses `[impl."…"]`, but `described_into` dropped it.
   - That `use` takes only a package (NK1337).
   - How a test describes a Rust type: `[type."…"]`, and a constructor function must not be named `new` (NK1149).
   - The test harness of `a_nikaia_type_implements_a_rust_trait.nika`.
3. **Checks run:** old-binary probes of all shapes (worth it: they showed items 1 and 2 already passed), two cycles, the test filter `rust_trait` (11 tests), clippy, fmt, pre-push (green, 965 expectations). Wasted: my first `nikaia run` on the test files inside `tests/compiler`, which refuses them as not the entry point. Copying them to the scratchpad was the right way.
4. **One change:** the brief could say "an issue's *Today* names a function: run `where.nika` on the NK code's emitter first". Even simpler, the facts could note that a bound by a trait the package does not declare fails open in `answers_for`.
5. **Issue judged:**
   - `wrong I7`: it names `bound_met` as the check; the call site is `answers_for`, and items 1 and 2 already passed.
   - `broke I5`: the probe never ran, since `use shapes::Area` is NK1337 and `List[Square](..)` is NK1135.
   - `knowledge: Core | crate-description tests copy the helpers of tests/compiler/tests/a_nikaia_type_implements_a_rust_trait.nika (project, described with the source hash, ran)`.
6. **Traps:**
   - `Fact: Core | A test program under tests/compiler/tests is refused by nikaia run as not the entry point; copy it to the scratchpad to run it on the old binary for the fails-before record.`
   - `Fact: Core | nikaia fmt on a check_*.nika rewrites old-shape if heads outside your hunk; take HEAD's file and re-apply only your edit before committing.`
   - `Fact: Core | A described Rust function named new is called as shapes::Circle::new and refused NK1149; give a test's constructor another name.`
7. **Next builder in the area:**
   - `Fact: Ledger and bounds proofs | A bound's call-site check is CheckState.answers_for (check_decls.nika); bound_met (traits.nika) covers only trait arguments and associated types; described traits are recognised by traits::described_trait and recorded impls by recorded_rust_impl (2026-12-19, 0cc9fe2f4).`
   - `Fact: Ledger and bounds proofs | Description data reaches the checker through ledger_ops::described_into, called by Rust foreign_library in project.rs; a new description table must be merged there, or the checker never sees it (2026-12-19, 0cc9fe2f4).`
