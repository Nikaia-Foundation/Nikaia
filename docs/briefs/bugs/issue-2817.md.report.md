Result: partial
Files: crates/nikaia-std/src/compiler/prover_loops.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_loops.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/lowered/logic/lowered.rs crates/nikaia-std/src/compiler/lowered/logic/lowered/sv_sat.rs tests/compiler/tests/a_counter_bounded_by_one_conjunct_of_the_guard_is_proved.nika tests/compiler/tests/a_counter_bounded_by_one_conjunct_of_the_guard_is_proved.stdout tests/compiler/tests/a_mask_first_taken_by_a_fallback_is_below_64.nika tests/compiler/tests/a_mask_first_taken_by_a_fallback_is_below_64.stdout benches/brc/fast.nika
Commit: prover: a loop's counter is bounded by one conjunct of its guard; Mask::first's ensures hold under ??
Body: prover_loops `loop_record`: a condition claim_term cannot read whole still gives its readable `&&` parts (claim_parts) to the turn, its exit stays empty (new `way_out` param of loop_record_of, so the exit is never weakened); `loop_candidates` tries each conjunct of the guard for the counter-against-bound and interval rules (`while cut > 0 && b[cut - 1] != 10 { cut -= 1 }` now proves `cut >= 0`). prover_walk `prover_found_facts`: a std ensures without `result == null ||` is said of the number the option holds (ADR-377 D7), so `m.first() ?? -1` then `if hit >= 0` proves `hit < 64`. Lowered: logic sv_sat.rs gains a proven write (`falsified[at]`). fast.nika's merge passes `s.name.len()` so slot_of's precondition holds. Both new tests failed with NK1300 on the unfixed binary. No bisect: history starts 2026-11-15.
Part: #2817
Tests: both new tests/compiler tests green --both-settings (each NK1300 on the unfixed binary); clippy --all-targets clean; lower-std fixpoint clean; fast.nika still 3 unproved calls (lines 143, 174, 178)
Gate: green
Deviation: none
Found: a loop inside an `if` branch loses its facts after the join: `fn scan(b: ref Bytes) -> i64 { let n = b.len(); let mut cut = 0; if n > 5 { while cut < 3 { cut += 1 } }; assert(cut <= 3); return cut }` with `nikaia check --asserts` gives "refused, not proved: nothing before it shows it", should be proved as without the `if` ("proved through the loop that changes `cut`, with the invariant `cut >= 0 && cut < 4`"); suspected prover_scope.nika `forget` (line 253) drops the branch's LoopRecord when the join forgets `cut`, and prover_join_arms carries no loop fact past the join (check: trace scope.loops at prover_join_arms); this blocks benches/brc/fast.nika `scan` (run calls at lines 174, 178)
Found: benches/brc/fast.nika line 143 `self.slot_of(w0, w1, len, buf, pos)` in `run` is not proved (NK1300 precondition `pos + len <= buf.len()`): needs the outer `while true` invariant `pos < stop` with `stop <= buf.len() - MARGIN` and `len <= 100`; cause unknown, not traced (probe: `target/fast/nikaia check src/main.nika` on a package holding benches/brc/fast.nika as main.nika)
Needs: #2817 again after the Found on loop facts past an if join is built
Changelog: Prover: a loop's guard is read conjunct by conjunct — `while cut > 0 && b[cut - 1] != 10` bounds `cut` though the byte test is unreadable — and `Mask::first`'s ensures hold of the number under `??`.
Issue: fits docs/issues.md; the Found's single cause was really three (Mask::first under ??, a guard's conjuncts, loop facts past an if join)
Comment: #2817 two of three causes fixed (guard conjuncts, Mask::first under ??); left: loop facts inside an if branch are lost after the join (scan), and the outer-loop bound for slot_of in run
Friction: none
Disk freed: none, cache 2.0G, disk 12G free, no new entry over 100 MB
Reviewed: cdc8aef41f45d5894d24559c69201cfdb89ba5097600280ebf76a1d9abdab2ff
Pushed: local 0a3515230db066f0e3901ed49bd5faed19c84462
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-01: accepted as partial; two of three causes are fixed and pushed in 26f7dc9c. The loop facts lost after an if join are filed as #3021 (queued). #2817 stays open, labelled blocked on #3021; the slot_of precondition in run (line 143) stays in #2817 for the next run.
