1. **Most cost:** each try on sv_sat.nika is a 3–3.5 minute whole-package `check --bounds`, and each change to a `bounds_*.nika` file meant a 7–10 minute re-proving cycle. Rule-check walks print nothing under `--bounds-trace`, so I needed two debug builds with prints in the lowered Rust.
2. **Looked up:** how `rules_settle`, `rules_holding_why`, `derived_note` and `derived_order` work together (callers before callees, entries set late); the `field_types`/`fields_mark` fallback in bounds_frame.nika; how `keep`/`book.traced` store a walk's trace, to know a second walk is safe for the proof book.
3. **Checks:**
   - Useful: the `--asserts` run (found rules against the walk's held rules); the p2/p3 probes; the env-gated debug prints; the site diff of `lower-std --bounds`.
   - Wasted: raising the cap to 2048 (the cap was not the cause); the `--bounds-trace 955` run (prints no rule-check walk); a redundant sleep-loop waiter.
4. **Biggest saving:** a builder.md or facts line saying that `--bounds-trace` never shows rule-check walks, and how to print a rule-check failure in the lowered `rules_exit`.
5. **Issue judged:**
   - `wrong I7`: the suspect "bounds_frame records a bare `value`" was right, but the source was sv_simplex.nika's if-bound and method-bound locals, not any `value` write.
   - `broke I7`: the result-rule cause was marked "not found" with no settling check named.
   - `knowledge: Prover | a callee's derived entry is set only right before its own walk, so rules that need it are absent in every body walked earlier.`
6. **Traps for the next builder:**
   - `Fact: Prover | --bounds-trace prints only the main walk's goals, never the rule-check walks of rules_holding_why; trace those with an env-gated eprintln in lowered rules_exit.`
   - `Fact: Prover | fields_mark falls back to the bare field name for a base it cannot type, which drops that field's rules from every struct of the package; find the culprit with an env-gated print at that fallback.`
   - `Fact: Core | pre-push checks lowered-digest per commit, so two compiler fixes lowered together cannot be split into two commits without another lower-std.`
7. **First facts for the next builder here:**
   - `Fact: Prover | measure the logic package with check --bounds packages/logic/src/sv_sat.nika (3m14s, 2026-12-05, a2b4703b): sv_sat.nika 85/159 indexes, 70/132 operations.`
   - `Fact: Prover | lower-std --bounds --asserts on 2026-12-05 (a2b4703b): 3629/4592 indexes, 1750/2698 operations, 3m41s wall; run proved.nika from the directory holding the file (it needs a relative path).`
   - `Fact: Prover | open at a2b4703b: sv_sat.nika 809 and 951 stay checked because heap_pop fails result heap_pop even when given all 9 index heap rules; suspected cause is in rules_holding_why (bounds_rules.nika).`
