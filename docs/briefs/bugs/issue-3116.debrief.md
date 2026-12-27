1. **Most cost:** building a package probe that compiled at all. A missing `throws`, then `?` on a function that does not throw, then `to_i64` on `u8` and a `??` move each cost a rerun. Reaching the counters through `a_caught_error_field_is_proved_once` was quick once I found it.
2. **Looked up:** the brief could have handed me these.
   - The counter that shows the hand-over: `NIKAIA_PROVER_COUNTS=1` with `lower --no-cache`, read as "N units walked through loops".
   - The existing test that uses that counter.
   - That 65d0d3faf (#3114's own fix) had already added the String/str comparison in `question_of`.
3. **Checks:**
   - Useful: a package probe, two shapes (`String?`, `bytes`), `drive.nika` lowered with the counters, the new test with `--both-settings`, a fails-before build with the comparison off, the rebuild, and pre-push.
   - Wasted: the `String?` variant. Its field lowered as `Option<&str>`, so no keep happened and it tested nothing.
   - Risk: the fails-before build put a deliberately broken compiler in the shared `target/fast` for about two minutes, and I restored `bounds.rs` with a single-file `git checkout`. `$NIKAIA_OLD` predates no such switch, so there was no safer route.
4. **One change:** a filed `Found:` that its own run's commit already addressed should name that commit in the issue. The first *To build* item then becomes "pin it", stated plainly.
5. **What the issue lacked:**
   - `wrong I13`: the Found said the hand-over fails, but the filing run's own commit 65d0d3faf had closed it by the "compare up to String/str" option. The supervisor's decision (2026-12-06) came after that fix and does not mention it.
   - `broke I5`: there is no runnable probe. It gives "node of sha.len() in drive.nika" but no command or expected counter output.
   - `knowledge: Probes | NIKAIA_PROVER_COUNTS=1 nikaia lower --no-cache prints "N units walked through loops"; 1 per unit means the lowering took the ledger's proof (ADR-prover-loops-v1 D16).`
6. **Traps:**
   - `Fact: Probes | A ledger-to-lowering hand-over is tested with a package probe lowered with NIKAIA_PROVER_COUNTS=1, expecting "1 units walked through loops"; tests/compiler/tests/a_caught_error_field_is_proved_once.nika is the template.`
   - `Fact: Core | A fails-before for a Rust fix can switch the fix off in place (e.g. a "false &&" guard), build, run the test, restore and rebuild, but the shared target/fast is broken meanwhile; say so in Tests.`
7. **Same work area:**
   - `Fact: Ledger and bounds proofs | question_of (crates/nikaia/src/bounds.rs) hashes a String receiver as str where text_twins_alike holds (65d0d3faf, #3114), so a String parameter that keeps moves in still hands over; pinned by a_kept_text_parameter_is_proved_once (b5501f6b, 2026-12-14).`
   - `Fact: Ledger and bounds proofs | lowering scripts/drive.nika --no-cache walks 1 unit through loops, about 3 s wall clock (target/fast, develop 19a76a905, 2026-12-14).`
