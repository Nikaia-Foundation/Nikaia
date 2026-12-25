1. **Cost:** waiting. The `it` run took 625 s, then 366 s for the second commit, plus about 15 minutes of `nikaia test` filters per commit. The three neighbour fixes doubled that.
2. **Looked up:** how an open number travels (`open_numbers`, `open_walks`, `open_tails`, `open_literal_lists`), read from `check_numbers3/4/5.nika` and `check_flow.nika`. I also looked up how to bless a new `.stderr`.
3. **Checks:** probes on the old and new binaries, 13 test filters, 11 `it` modules, clippy, fmt, pre-push and the `lower-std` fixpoint.
   - **Wasted:** the first clippy run (cut off by `head`), one `--details` call without `--known`, and one red walker test on a binary built before the last `lower-std`.
   - **Report error:** it says "the probe and 27 more" shapes gave NK1343 before the fix. Recounted from the output, it is 25 including the probe; please correct that line.
4. **One change:** the cycle command should do the second build itself when `lower-std` changed a lowered file. I missed that because I only looked at `git status` at the end.
5. **Issue:** `complete`. The probe, expected output and suspected cause all held.
   - `knowledge: Lowering and lower-std | A lambda's value reaches the walk after it through open_lambda_value and open_tails in check_numbers4.nika.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A checker change can alter lowered/logic/ too; if the second lower-std changes any file, build again before nikaia test, or lower_std_names_the_walker_it_was_built_from fails.`
   - `Fact: Probes | To record a new refusal test, create an empty NAME.stderr first, then run nikaia test --bless --filter NAME.`
   - `Fact: Core | Never pipe clippy into head: read its exit code, since the manifest warnings fill the first lines.`
7. **Same area next:**
   - `Fact: Open numbers | Entries are made and joined in check_numbers4.nika, decided in numbers_typed_by_their_uses (check_numbers3.nika), and for bindings are set in check_core_stmt_for.`
   - `Fact: Open numbers | Probe with a literal past i32 used as a u64 (3000000000): a small literal hides a missing ask, because rustc infers its type.`
   - `Fact: Open numbers | At 5d6bd142 (2026-12-25), max, fold and extend over a walk still do not ask the walk's number.`
