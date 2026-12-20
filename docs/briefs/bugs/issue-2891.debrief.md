1. **What cost the most:** the two build cycles, which I waited out in the background: `lower-std` → build → `lower-std`, then a fixpoint build plus tests and clippy. The fix needed only a few turns because the issue's traced cause was right.
2. **What I looked up:**
   - That `block::Text` comes from `crates/unsafe/task-block/src/text.rs` and implements `AsRef<str>`. Knowing this made `as_text` safe for every kind of text key.
   - Which form `emit_core_key` writes for `FactKeyForm::Viewed`.
   - That `scripts/probe.nika --file` refuses a path in the scratchpad.
3. **Checks run:** the probe, a matrix of four shapes on the old binary, the cycle, the fixpoint comparison, the new test on the new and old binaries, clippy, pre-push and the commit dry run. None was wasted. I could have skipped my own `as_text` grep of the lowered diff, but it showed the 187 changed files were harmless.
4. **One change that would have saved the most:** builder.md could say that a checker change to a lookup's key form rewrites most lowered files. Then the 187-file diff is expected, and the builder only checks that every added line has the same shape.
5. **What the issue lacked:** `complete`. It had the probe, the traced cause with file and function, and the expected result. `knowledge: Probes | probe.nika --file accepts only a path below the working directory; run a scratchpad probe with plain nikaia run from its directory.`
6. **Traps the next builder will meet:**
   - Fact: Lowering and lower-std | A change in how `check_reads.nika` passes a lookup key rewrites around 190 lowered files (every map `get` or `contains` in the tools), so check by grepping that every added line has the new form, not by reading the diff.
   - Fact: Probes | A `let`-bound call result inserted into a mixed-text-key map is wrapped in `hold_near` and Rust refuses it (NK1343), while the inline call works, so probe mixed keys with `k.clone()` until that is fixed.
7. Fact: none
