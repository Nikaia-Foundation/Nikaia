Result: blocked
Pushed: none
Tests: none run (nothing built); probe: `target/fast/nikaia lower examples/1brc.nika` (HEAD 91454eca1) gives `self.sum += temp as i64;` in `Stats::add` and `self.sum += other.sum;` in `Stats::merge` (both checked), while `count` gives `nikaia_std::proven::add::<i64>(self.count, 1)`
Gate: green
Deviation: none
Found: ADR-367 D4 for 1BRC's `sum` needs the step's growth `k = 999` from `temp`, and `temp` is the result of rule `TENTHS` (`temp:TENTHS` in MEASUREMENT, then `Reading { name, temp }`, then `stats.add(m.temp)`). ADR-314 D1's last bullet says "a binding of another rule is that rule's result type; a numeric result carries no bound", §7 lists "A rule's result as a bounded number" as not decided, and ADR-367 §7 leaves out "a `k` that depends on the step's input beyond what ADR-314 proves of a binding". Today `fb_literal_amount` (crates/nikaia-std/src/compiler/fold_bound.nika, `FbWalk::write`, traced) gives a `k` only for a literal amount, so `sum` is poisoned and never reaches D4. Expected: |TENTHS| <= 999, proved from `dec[i32](digit{1,2})` (0..=99) and the action `whole * 10 + text::digit_value(frac)` with `-value`, then carried through the struct field and the method parameter into `k`. no decision yet
Needs: supervisor decision: whether a rule's result proved within a bound (ADR-314 §7, "A rule's result as a bounded number") is a fact for its bindings, and whether that bound may reach a fold step's `k` through a struct field and a method parameter (ADR-367 §7)
Changelog: none
Issue: wrong I7: |temp| <= 999 does not follow "from dec[i32](digit{1,2}) and the action under ADR-314 D1": D1's last bullet gives another rule's numeric result no bound, and §7 leaves that open; broke I3: no `Needs` line names the undecided rule-result bound that D4 for `sum` waits for; the stale site lines (`emit_core_calls.nika:792`, `emit_core_leaves.nika:566`) no longer point at fold code
Friction: none
Comment: #432 Run 2 stopped, blocked: 1BRC's `sum += temp as i64` has no growth `k`, because `temp` is the result of rule TENTHS, and ADR-314 D1 and §7 leave a rule's numeric result unbounded ("A rule's result as a bounded number", not decided). D4 can version a fold only for a field that has a `k`, and today only a literal amount gives one (`fb_literal_amount` in fold_bound.nika). D4 for a literal `k > 1` (for example `acc.total += 100` over a rule of width 1) could be built without that decision, but it would not satisfy *Done when*. The site lines in *To build* are stale: the par_fold entry call is now in `emit_core_calls.nika` near line 1866 (`parse_pieces`).
Disk freed: none (target/nikaia-project-tests 2.8G, / 9.6G free, no cache entries of this run)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #3500
