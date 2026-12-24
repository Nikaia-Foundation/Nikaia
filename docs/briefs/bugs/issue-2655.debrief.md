1. **What cost the most:** tracing the checker. I read `check_exprs.nika`, `check_core_call.nika` and `check_core_args.nika`, and the cause was in none of them. Only probing option shapes (a user `fn` option, a struct literal option, a variant built before the call) showed the pattern: "written out inside an option". That pointed me to `text_tiers.nika`. The 15-minute build cycle mostly ran in the background.
2. **What I looked up:** that the checker reads a binding's text tier from the tier pass, and where options are walked (`std_option_lists`, `own_option_containers`, `program_option_texts`). The brief could have said "a view-versus-own NK1106 on a literal binding is a tier fact; start in `text_tiers.nika`".
3. **Checks:**
   - Useful: the issue's probe; the neighbour-shape probes; the new test on `$NIKAIA_OLD` (it failed there); one build cycle (it stayed a fixpoint); the `option`, `tier`, `process`, `literal` and `kept` test filters; clippy on `nikaia-std`; `pre-push`; the dry-run commit.
   - Wasted: the first `kept` run, whose 5 "settings disagree" failures came from `target/fast` being rebuilt mid-run. I also ran the `kept` tests on `$NIKAIA_OLD` and `pre-push` twice more just to read its summary.
4. **Change that would save the most:** builder.md should say to run long test runs with `$NIKAIA_OLD` or a private copy of the new binary when other agents may rebuild `target/fast`. Also, `pre-push` should print its check summary last, after the NK1308 warnings.
5. **What the issue lacked:**
   - `wrong I7`: the cause was marked "traced" to NK1106's help text and the checker's origin of the binding; the real cause was `text_tiers.nika` `tier_expr` never walking option values. My report filed this as `broke I7`; `wrong I7` is the right kind.
   - `broke I5`: the probe was a single shape. It never said the failure needs a value written out inside an option, while `E::T(text)` as a positional argument works.
6. **Traps for the next builder:**
   - Fact: Lowering and lower-std | The text-tier walk (`tier_expr` in `text_tiers.nika`) is where a literal-bound name becomes a view or text of its own; an NK1106 "view of a String" on a `let t: String = "…"` comes from a position this walk skipped, not from the checker.
   - Fact: Core | A test run through `target/fast/nikaia` can show "the settings disagree" when another agent rebuilds the binary mid-run; rerun the failing program alone before suspecting your change.
7. **For the next builder in this area:**
   - Fact: Text tiers | Option values (`config`) were not walked by `tier_expr` before commit f1b39002 (2026-11-29); any other shape that misses a keep should first be checked for a sub-expression the walk never visits.
