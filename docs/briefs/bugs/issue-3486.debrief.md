1. **Most time:** the background build cycle (old binary's `lower-std`, build, then new binary's `lower-std`), about 10 minutes. I also lost a few turns on the `.stderr` test file: `--bless` and `--bless-stderr` don't write one for a program that is refused, so I wrote it by hand from `nikaia check` run inside `tests/compiler`.
2. **Looked up:**
   - the "H grammar above" from #3465, which the issue cites but does not include;
   - where the checker refuses f-string holes (`check_exprs.nika`, `a_value_with_no_text_in_a_hole`);
   - ADR-text-positions-v3 D11, to settle refuse vs. print.
3. **Checks run:**
   - Useful: the probe on `develop`, the struct and map neighbour probes, the one cycle, the new test on both binaries, the `hole` and `print` filters, `pre-push` with `expectations`.
   - Wasted: the first `--bless` attempt, and one `scripts/probe.nika --file` call that refused a scratchpad path.
4. **Change that would have saved the most:** a builder.md line saying that a test expected to be refused gets its `.stderr` from `nikaia check tests/NAME.nika > tests/NAME.stderr` run inside `tests/compiler`, because `--bless` does not write it.
5. **What the issue lacked:**
   - The probe refers to "the H grammar above" without the snippet: `broke I5`.
   - The suspected cause was half right. The checker does let `Pos` through, but missing Display is on purpose under D11, so the fix is a refusal: `wrong I7: the cause is the std-type pass-through in a_value_with_no_text_in_a_hole; no Display for Pos is by design (ADR-text-positions-v3 D11)`.
6. **Traps:**
   - Fact: Core | `scripts/probe.nika --file` refuses a path outside the working directory, so run a scratchpad probe with `target/fast/nikaia run FILE` from the scratchpad instead.
   - Fact: Core | `nikaia test --bless` and `--bless-stderr` write no `.stderr` for a program that is refused; write it with `nikaia check tests/NAME.nika > tests/NAME.stderr 2>&1` from `tests/compiler`.
   - Fact: Lowering and lower-std | `nikaia fmt` of `check_exprs.nika` reflows multi-line `&&`/`||` conditions that HEAD still has in the old indentation, so a format-only split costs its own lowering run.
7. **Work area:**
   - Fact: Checker | NK1201 refusals for values with no text form live in `a_value_with_no_text_in_a_hole` (`check_exprs.nika`), which skips every `std` `::` type except the ones it names (`text::Pos` since a3d38f4e, 2026-12-16), so another `std` type without a Rust Display would slip through the same way.
