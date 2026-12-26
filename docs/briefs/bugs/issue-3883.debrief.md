1. **Cost:** five build and `lower-std` cycles of about 10-13 minutes each. Two were avoidable: probes for cuts, typed `let mut`, two brackets and tuples came after the first build. The sweep over all `.nika` files also lost about 25 minutes re-proving `packages/logic` file by file.
2. **Looked up:** where a mutation is checked (`check_reports.nika`, `a_changed_binding_says_mut`), how `let mut` views are recorded (`mut_view_reads`, `lent_lets`), ADR-views-v5 D5/D18/D21/D31, and ADR-279's paragraph on list elements (#4597).
3. **Checks:** probe matrix, `lower-std` fixpoint, clippy, pre-push twice (1117 expectations), `nikaia test` filters, 302 `it` tests, page examples, old/new sweep. Wasted: `cargo test -p nikaia-compiler --lib check` (0 tests exist), the sweep's `packages/logic` part, most of the filters run before the tuple change, and a `tail` that followed its own output to 5 GB.
4. **One change:** `builder.md` should give the cycle as a script that prints each exit code. Its `grep` form shows nothing both when `lower-std` succeeds and when it is killed for memory, which cost me one extra cycle.
5. **Issue:**
   - `wrong I7`: `check_access.nika` holds no mutation check; the check is in `check_reports.nika`.
   - `broke I6`: no code or ADR was named for the `??` shapes, which need NK1131 (ADR-279), not D18's refusal.
   - `rules-gap`: one Found joined shapes with three separate causes (plain element, block jump, owned fallback).
   - `knowledge: Probes | A let mut view defect is probed on a mut list too, since the block-jump and first()/last() shapes failed there as well.`
6. **Traps:**
   - `Fact: Lowering and lower-std | An empty filtered lower-std output is no proof of success; print its exit code, since a run killed for memory prints nothing either.`
   - `Fact: Scripts | nikaia test --bless writes no missing .stderr; create an empty one first.`
   - `Fact: Probes | nikaia check on single files of packages/logic re-proves for minutes and can leave a target/ in the package; leave them out of a sweep.`
7. **Same area:**
   - `Fact: Mutation checks | a_changed_binding_says_mut (check_reports.nika) refuses every change; read-only let mut views are in flow.read_only_views, and self without mut is bound as CheckKind::Receiver (2026-12-24, bd655777).`
   - `Fact: Mutation checks | pre-push's expectations step runs 1117 tests and shows every changed refusal (2026-12-24, before bd655777).`
