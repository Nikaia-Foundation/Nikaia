1. **Most turns or time.** Finding the third cause: `result heap_pop X` and `index heap X` are checked in different batches of candidates (#2786, 128 per batch). No trace shows what a rule check is given, so it took two debug builds with eprintln in `rules_exit`/`rules_position`, about 10 minutes each. The fix that made the test pass did not fix sv_sat, because the test has too few candidates to fill two batches.
2. **Looked up.** `rules_holding_why` and its batching; how `rules_give` hands out `index`/`inner` rules (in `rule_facts`, outside the 256 cap); `bounding_hold` and `bounding_nearest`. The arena does not share nodes, so a check on ids misses equal facts.
3. **Checks.** The cycle three times, the sv_sat probe three times, tests/compiler once, bless twice, fmt, clippy, pre-push. Wasted:
   - The first tests/compiler run, where my own test failed because I reformatted it mid-run.
   - One bless before `nikaia fmt`. Formatting shifted the lines, so I blessed again.
4. **One change to the brief or builder.md.** "Format a new test program before `--bless`: `.bounds` keys sites by line."
5. **What the issue lacked.**
   - `wrong I7`: the suspected circular weakening in `rules_holding_why` is not the cause.
   - `knowledge: Ledger and bounds proofs | rules_holding_why checks candidates in batches of most_held()/2, and each batch's walk is given only its own rules, so a rule that relies on another batch's rule fails even though it holds.`
   - `rules-gap`: a probe of the rule-check walk (what a rule check was given) would have saved a debug build.
6. Facts:
   - `Fact: Ledger and bounds proofs | TermArena makes a new node per build, so compare facts with bounding_same, never by id.`
   - `Fact: Core | A test program reproducing a found-rules defect from a large type may not reproduce it, since types with more than 128 candidates split into batches; check the original probe too.`
   - `Fact: Core | Run nikaia fmt on a new test program before --bless, since fmt moves lines and .bounds is keyed by line.`
7. Facts:
   - `Fact: Ledger and bounds proofs | Key files: bounds_walk.nika (bounding_hold, bounding_nearest) and bounds_rules.nika (rules_holding_why, rules_give).`
   - `Fact: Ledger and bounds proofs | Measure: nikaia check --bounds packages/logic/src/sv_sat.nika, several minutes. At 73e19c879 (2026-12-06): sv_sat 93/159 indexes and 82/132 operations proved, was 92/159.`
