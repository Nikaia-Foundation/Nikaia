1. **Most turns:** the run-time breakage in `scripts/solver.nika`. The `is_operand` guards from ccb905bb9 called `exit(2)` on the script's own absolute paths (from `current_main`/`current_exe`), and all 3 solver tests failed. Tracing why each guard existed took about 15 turns. It turned up a prover gap: a `let`-bound f-string was judged as a whole, not by its start. On top of that, compaction made me dig the old test command back out of the transcript.
2. **Looked up:** where `ProverScope` is copied (`unknown`, `rebind`, `blind`). Also the `Root::join`/`.path()` API, and that `Root::Anywhere.join("/abs")` gives `"."`. And the fact that `$NIKAIA` has no setter in the repo.
3. **Checks run:**
   - The new test, first on the unfixed binary and then on mine.
   - 81 raw-sink/process tests under `--both-settings`.
   - The 3 solver tests, twice.
   - `test --std --filter operand`, the `lower-std` fixpoint, `pre-push`, and two counts of warnings across `scripts/`.
   - Wasted: the first solver test run, which only confirmed a failure that grepping for guards would have shown, and one `nikaia run` of a test file, which `run` refuses.
4. **One change:** builder.md should say: "after changing a runtime check, grep `scripts/` and `tools/` for its callers, and run the tests of each caller that guards with it".
5. **What the issue lacked:**
   - `broke I5`: item 6 lists callers but has no probe of the run-time effect. The solver guards exit on absolute paths, which the new `/` rule turns into a regression.
   - `broke I3`: item 4 needs the D7 run-time check (#2694 item 4, still open), but the issue has no `Needs #2694`.
   - `rules-gap`: item 6 is scoped as "our callers", but it is about 37 sites across 6 scripts, too much for one run alongside items 1–5.
   - `knowledge: Lowering | an optional value in compiler .nika takes `scope.map[k]?.clone() ?? fallback` after a `contains_key` check; `?? null` and `String? = null` locals inside loops draw NK1185/NK2105`.
6. **Traps:**
   - Fact: Core | `nikaia run tests/X.nika` refuses a test program; bless with `nikaia test --project tests/compiler --filter X --bless`.
   - Fact: Self-hosting | `fs::Root::Anywhere.join(p)` with an absolute `p` gives `"."`, so an absolute path from outside cannot be proved through a root.
7. **Work area (raw sinks, ADR-raw-sinks-1 D18):**
   - Fact: Raw sinks | key files: `prover_walk.nika` (`raw_sink_option_start`, `raw_sink_first_part`, `raw_sink_option_pushed`) and `prover_scope.nika` (`starts`/`start_names`, new in 653abd8b).
   - Fact: Raw sinks | measure: run `nikaia check` on each `scripts/*.nika` and count lines matching `may read as an option`. Total 162 before #2722 and 187 at 653abd8b (2026-11-22). The rest are in agent/commit/cycle/status/drive and come from `"--"` no longer proving.
