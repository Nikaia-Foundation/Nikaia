1. **Cost:** waiting on test and pre-push runs (two rounds, roughly 10 to 20 minutes each), then about ten turns reading the checker to see how an arm becomes a taking one (`handed`, `parts_out`, `taking_arms`).
2. **Looked up:** ADR-views-v5 D33 (its file is `adr-views-v5.md`, lower case); the path `check_core_flow_arm` → `parts_taken_out_of_a_mut_parameter` → the taking arm in `emit_core_match.nika`; the #1140 rule that one branch alone may not give the part back.
3. **Checks:** about 35 probes, `lower-std` and build cycles, filtered `tests/compiler` at both settings, `it` filters, clippy twice, pre-push twice. Wasted: one clippy run whose result my `grep | head` cut off, one 10-minute wait loop that timed out, and overlapping filters (`arm`/`an_arm_`, `mut_`, `match`) run twice.
4. **One change:** have `builder.md` name one command that runs the tests touched by a list of filters once, without overlap, and prints only failures and exit codes.
5. **Issue lacked:**
   - `broke I7`: the cause was given as unknown and only one shape was named; the arm's value, a late read, a nested arm, a `for mut` element and `mut self` failed too.
   - `knowledge: Lowering and lower-std | An arm over a mut place takes its parts by value only if check_reads.nika's parts_taken_out_of_a_mut_parameter puts it in facts.taking_arms.`
6. **Traps:**
   - Fact: Lowering and lower-std | `nikaia fmt` on an old-style compiler file is undone to your own hunks with `git merge-file MINE FMT_OF_HEAD HEAD`.
   - Fact: Core | A number bound by a `match` arm is the arm's own copy (#730), so `n += 1` there does not change the place.
   - Fact: Core | After `commit.nika` notes it could not update the shared index, run the `git restore --staged` it prints, or your new files show as staged deletions.
7. **Same area:**
   - Fact: Taking arms (NK2108) | Key files: `check_reads.nika` (`parts_an_arm_gives_out`), `check_takes.nika` (`a_part_left_out`), `check_boundary.nika` (`a_place_matched_in_place`), `emit_core_match.nika`.
   - Fact: Taking arms (NK2108) | The parts are out from where the arm opens, so every way out after it is asked, also on branches that took nothing (#1140; 17104bf7, 2026-12-24).
   - Fact: Taking arms (NK2108) | Still open at 62a253cb (2026-12-24): a nullable `mut` parameter taken whole, a `let` over a part beside a made value, and `self = X` in `mut self`.
