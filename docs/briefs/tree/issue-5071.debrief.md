1. **Most time:** three `lower-std` runs with the old binary and two builds with a second `lower-std`, about 10 minutes or more per cycle. One full cycle was avoidable: I started it before adding `match` arms, lambda parameters and the let-order fix.
2. **Looked up:** the tree-walk helpers (`check_visit.nika`, `visited_in_stmt`, `frame_pattern_names`) and the type helpers (`written_ty`, `bind`, `substitute` in `ty.nika`). No ADR lookup was needed.
3. **Checks:** 16 small probes, the known defect, six `nikaia test` filters, `it` filter `views`, clippy, pre-push and callgrind on two files. Wasted: the first clippy run, whose output I cut at ten warning lines and had to repeat for its exit code. The six filters also overlap.
4. **One change:** have `builder.md` say "probe the neighbouring shapes and write every edit before the first `lower-std`, including the ones you plan to add later".
5. **Issue:** `complete` for the defect and its cause. Two facts I had to find out:
   - `knowledge: Lowering and lower-std | views_stored_in runs without the checker's let_types, so a receiver's type there must come from the source and the ledgers (type_made in views.nika).`
   - `knowledge: Core | visited_in_stmt goes into blocks but skips match guards, while check_visit_children stays outside blocks and skips f-string holes.`
6. **Traps:**
   - `Fact: Lowering and lower-std | nikaia fmt on views.nika also reformats old if-heads; diff HEAD's file against its formatted copy and patch that difference back out before the cycle, since byte offsets name lowered tuples.`
   - `Fact: Core | A new .stderr test needs an empty NAME.stderr beside it before nikaia test --bless fills it in; without one the bless run fails.`
   - `Fact: Core | Judge clippy by its exit code, because cargo's unused-dependency warnings fill a filtered head and hide errors.`
7. **Work area (views, NK2302):**
   - `Fact: Views and NK2302 | Here.made in views.nika is a scoped stack of locals and their types; whoever walks a new binding form pushes its names and truncates the stack at the end of the scope.`
   - `Fact: Views and NK2302 | nikaia check on a copy of libraries.nika under callgrind: 518.9 M instructions before, 519.3 M after (2026-12-25, a49a0e0117 against the build of 0279b08f).`
