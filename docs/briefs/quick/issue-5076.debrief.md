1. **Cost:** the build cycles (`lower-std`, build, `lower-std`), 10 to 20 minutes each. Three ran to the end and two I stopped myself: one for a gap in my own change, one because the old binary refused a line (NK2105 on `met`). The third full cycle was only needed because I built before tracing why `match ks[at]` still failed.
2. **Looked up:** ADR-views-v5 D5, D18, D23 and D33 (the issue cited ADR-277 D17), how an arm takes its parts (`parts_an_arm_gives_out`, `parts_taken_out_of_a_mut_parameter`, `taking_arms`), and where a `let` decides view or taking (`check_core_stmt_let`, `kept_names`).
3. **Checks:** about 45 probes, eight `tests/compiler` filters, `a_let_` at both settings, `it` (33), clippy, pre-push (1145 expectations), `unproved.nika --check`, and the fixpoint. Wasted: the first full probe round on a build I then changed, and the overlap between the `view`, `lent` and `mut_` filters.
4. **One change:** have `builder.md`'s cycle stop when the first `lower-std` refuses, instead of going on to the build, and say to stop one's own run by PID, never `pkill -f`.
5. **Issue lacked:**
   - `wrong I5`: ADR-277 D17 is about a trait method's `keeps` column; the rule is ADR-views-v5 D5 and D23.
   - `broke I7`: the Found named one form; `mut self`, a field, `for mut`, nested choices and a kept name failed too.
   - `knowledge: Lowering and lower-std | A choice with one arm typed a view and one a value comes to Ty::Unknown, so check_core_stmt_let takes its is_open() branch and skips the rules for typed values.`
6. **Traps:**
   - `Fact: Core | Stop your own background cycle by its PID: pkill -f 'nikaia lower-std' matches every agent's run in the shared checkout.`
   - `Fact: Core | A red clippy that says only "could not compile" may be a memory kill: look for SIGKILL in check.log before looking for a lint.`
   - `Fact: Lowering and lower-std | nikaia fmt on check_core_stmt.nika or check_core_leaves.nika also reformats lines you did not touch, so restore HEAD's copy and reapply only your hunks.`
7. **Next builder, same area:**
   - `Fact: Views and taken parts | A let over a choice is decided in check_core_stmt_let (check_core_stmt.nika), views_and_made_arms_bound (check_arm_leaves.nika) and parts_an_arm_gives_out (check_reads.nika); flow.given_leaves marks leaves given out, flow.lent_part_leaves those that stay views.`
   - `Fact: Ledger and bounds proofs | unproved.nika --check was red on 2026-12-25 at 5748afdc, and in the driver's check of 5ca8b6d3 before it: overflow 969 (ledger 968), check_takes.nika 3 (ledger 2).`
