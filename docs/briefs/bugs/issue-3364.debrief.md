The fix for #3364 is committed locally as 47d8b330. The report is at /home/user/Nikaia/docs/briefs/bugs/issue-3364.md.report.md. The new test fails on the pre-change binary and passes on mine, and all 121 loop tests pass. When `break` replaces `continue` in the inner loop, it is still not proved; that is reported as a `Found:` line.

1. **Most turns:** designing a sound walk of an inner `while`/`for` in `prover_loops.nika`, then a time-boxed search on the `break` variant that found no cause. After the interruption, three test-harness surprises: every `.bounds` test fails when run from inside `tests/compiler`, `--bless` writes no `.bounds` file, and the HEAD binary in `target/bins` was no clean baseline.
2. **Looked up:** what `loop_inner_while`, `loop_inner_facts` and `loop_candidates` do; the `.bounds` test format (its header has no "written without their check" suffix); and NK1102, which refuses a string literal pushed inside a tuple.
3. **Checks run:**
   - Useful: the probe matrix (p, w, d, the soundness negatives n1–n4) on old and new binaries; the build cycle with the `lower-std` fixpoint; the new test on both binaries; `--filter loop` (121 passed); `cargo fmt`; pre-push.
   - Wasted: the trace rebuild for `break` (about 10 minutes); running the old HEAD-named binary as a baseline; the test runs from inside `tests/compiler`.
4. **One change:** builder.md should say: "run `nikaia test` from the repo root. A bounds test is NAME.nika + .stdout + .bounds, the file's own `check --bounds` section without the suffix, written by hand. `target/bins/<sha>` may hold the uncommitted shared tree."
5. **Issue lacked:**
   - `knowledge: Ledger and bounds proofs | before #3364, loop_block forgot every list length an inner while/for changes; loop_inner_while (#2889) is the place to walk an inner loop.`
   - Otherwise complete.
6. **Traps:**
   - `Fact: Core | nikaia test --project tests/compiler run from inside tests/compiler fails every .bounds test with a cargo "cyclic package dependency"; run it from the repo root.`
   - `Fact: Core | target/bins/<HEAD sha>/nikaia is built from the shared working tree, so it may already hold your uncommitted change; use a binary older than your first edit as the unfixed baseline.`
   - `Fact: Core | nikaia test --bless writes .stdout but not .bounds; the .bounds is the file's check --bounds section with the header's " - written without their check: ..." suffix removed.`
   - `Fact: Lowering | a string literal pushed into a (i64, String) tuple is a view (NK1102 on extend); bind a `let s: String` and push s.clone().`
7. **Next builder in this area:**
   - `Fact: Ledger and bounds proofs | inner-loop facts: prover_loops.nika loop_block → loop_inner_while/loop_inner_facts; candidate equalities: loop_alike in loop_candidates; trace with check --bounds-trace LINE.`
   - `Fact: Ledger and bounds proofs | 2026-12-09, commit 47d8b330: two_lists_pushed_together_in_an_inner_loop_keep_their_equal_length proves 7 of 7 indexes, against 5 of 7 on target/bins/f260cac6f751.`
   - `Fact: Ledger and bounds proofs | 2026-12-09, 47d8b330: with `if c < 0 { break }` before both pushes, ways[next] stays checked although loop_alike proposes the equality; suspected: loop_inner_while's break exit drops the equal-delta fact.`
