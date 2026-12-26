1. **What cost the most:** the false NK2305 that came up once `blocks` and `nodes` were shared. To get past it I had to trace the view checker, fix it in its own commit (48f0b879), and set the walker edits aside so the old binary could lower the fix. That came to two full cycles and the step-1 tests.
2. **What I looked up:**
   - how `nikaia test` filters (`--filter TEXT`, not positional);
   - that `vc_kept_in_places` reads the ledger's `stores` entries;
   - that `emit_stores_its_elements` is the shape it should mirror.
3. **Checks run:**
   - Useful: three callgrind runs, `cmp` of the gate output against base, the six filters with `--both-settings`, clippy, fmt, pre-push.
   - Wasted: one filter round with positional args ("unexpected argument"), and the first sum script (no gawk).
   - Partly wasted: the plain base callgrind rerun, needed only because the issue's 51.5k did not reproduce.
4. **Change that would have saved the most:** builder.md should state that a checker fix new code depends on must land in its own cycle before that code (the old binary lowers it). It should also give the exact `nikaia test --filter` form.
5. **What the issue lacked:**
   - `wrong I5`: the baseline of 51.5k grown<i64> calls gives 59,812 on 5009d89e3 with a plain callgrind count.
   - `rules-gap`: it did not warn that sharing walk lists across a recursive `mut` call meets view-checker limits (false NK2305).
   - `knowledge: Lowering | a list filled from a lent `ref Vec[ref T]` was a view of the list itself until 48f0b879`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test filters with --filter TEXT (repeatable), and a positional filter is refused as "unexpected argument".`
   - `Fact: Lowering | a checker fix that new .nika code depends on must be lowered and built in its own cycle first, since the old binary refuses the new code.`
   - `Fact: Core | pgrep -f with { or ^ in the pattern fails as a regex error; match on a plain substring of the command.`
7. **For the next builder in this area:**
   - `Fact: Performance | measure with valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika, then sum calls= under cfn list::grown::<i64> (2026-12-06).`
   - `Fact: Performance | grown<i64> calls: 59,812 on 5009d89e3 and 35,879 on 5c2f8958; Ir 856.4M to 846.6M (2026-12-06).`
   - `Fact: Performance | sites left at 5c2f8958: bounding_shape_key 5,266 (bounds_walk.nika:2136), lg_normal_of via proofs_normal 2,073, TermArena::read_by 1,492, panics_expr's check_visit_children 1,146.`
   - `Fact: Performance | a_let_of_an_if_or_match_value_is_proved already fails on 5009d89e3 (extra derived .bounds lines), so it is not a regression.`
