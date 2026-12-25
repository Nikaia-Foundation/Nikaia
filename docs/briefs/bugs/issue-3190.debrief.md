1. **Most turns:** tracing two causes, not the one the issue suspected. I first followed `lent_parameters`, then found `viewed` in `text_tiers`, and then the views.nika rsrc `!`/`=` marking. I also committed step 1 before running the existing refusal tests. That led to a fix-forward of the #1261 test.
2. **Looked up:** ADR-text-representation-v2 D4, D13 and D24. I also needed the meaning of the rsrc entry markers (`!`, `=`, `+`, `path:`) and how `rsrc_derived` and `rsrc_callee` turn them into each other. None of this is in the brief.
3. **Checks run:**
   - The issue probe on old and new binaries, and three soundness probes.
   - The 127 refusal tests with NK2302/NK1102/NK1106 in their `.stderr`.
   - Filter sweeps: `view`, `text`, `mixed` and `field`.
   - Each new test with `--both-settings` and on `$NIKAIA_OLD`, plus clippy on nikaia-std and pre-push.
   - **Wasted:** two probe runs that failed for syntax slips (a missing struct comma, a missing `throws` on `main`). The `field` sweep mostly repeated the `view` sweep.
4. **One change:** in builder.md, run the existing tests whose `.stderr` has the codes your change touches before the first commit, not after it.
5. **What the issue lacked:**
   - `wrong I7`: it suspected `lent_parameters`. The causes are `text_tiers` `viewed`, which typed a cut of a literal as a literal, and views.nika `rsrc_*`, which marked `!` instead of `=` into a mixed field.
   - `rules-gap`: it did not name the existing test a fix would flip (`a_view_pushed_beside_own_text_is_refused`, #1261).
6. **Traps the next builder will meet:**
   - Fact: Core | When `commit.nika` cannot update the shared index (index.lock held), drop any deleted path from the `git restore --staged` it suggests, or the whole restore fails.
   - Fact: Core | `nikaia run FILE` inside `tests/compiler` refuses a non-entry file, so copy a test to the scratchpad to run it on `$NIKAIA_OLD`.
   - Fact: Core | The tests are an easier place to check syntax than the spec: one-line `if {...}` blocks inside a function and struct fields without commas are parse errors.
7. **For the next builder in this area:**
   - Fact: Text tiers | `text_tiers.nika` `viewed` decides a cut's kind, and a cut of a literal is `still` (static, no literal), so beside owned text its position is mixed (4edb697e and 34c30168, 2026-12-06).
   - Fact: Text tiers | views.nika `rsrc_holds_either_text` and `rsrc_unmixed_all` decide whether a by-value parameter going into a struct field moves in (`=`) or is a view (`!`, NK2302) (4edb697e, 2026-12-06).
   - Fact: Text tiers | `Ev { text: line.trim() }` with `line` taken by value builds and runs on the old binary and on 4edb697e. Whether that is meant is not checked (2026-12-06).
