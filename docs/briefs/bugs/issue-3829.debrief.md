1. **Cost:** waiting, not turns. The eight `nikaia test --both-settings --filter` runs took about 25 minutes, and rerunning three of them on `$NIKAIA_OLD` added most of another 19. There were four build and `lower-std` cycles. One was lost because I re-applied hunks with `git diff -U0`, which misplaced them; another was needed because my first draft broke `mut self` receivers and `v.cut().clone()` followed by a move.
2. **Looked up:** how `buffers.nika` finds sources (`method_origins` against `call_origins`, `held_whole`, `made_arguments`), where the emitter puts a value into a keep (`argument_keep`, `emit_core_receiver`), and that `FnContract.mutates`, not `signature.mutable`, marks a `mut self` method.
3. **Checks:** probe matrix, `lower-std` fixpoint, eight test filters, `it` modules, clippy, fmt and pre-push. Wasted: two probe rounds refused for my own syntax errors, and the overlap between filters. The old-binary reruns did not explain the cold-run "settings differ" failures; those went away on rerun, cause still unknown.
4. **One change:** have `builder.md` say that a new keep source is probed for regressions before the first build (receiver changed, moved, copied with `.clone()`, in a loop), since programs that already compile can break.
5. **Issue:** `complete`. The function form `into_s(v)` already worked, which pointed straight at the cause.
   - `knowledge: Lowering and lower-std | In buffers.nika a call's argument becomes a keep source through held_whole and made_arguments, a method's receiver through viewed_receiver.`
6. Traps:
   - `Fact: Core | Never re-apply filtered hunks with git diff -U0 and git apply --unidiff-zero: they land at wrong lines without an error; run fmt on a scratch copy and take over only your own lines.`
   - `Fact: Lowering and lower-std | A mut self method is marked by FnContract.mutates; signature.mutable does not list self.`
   - `Fact: Probes | Write each method probe with its function twin (v.cut() and cut(v)): a twin that works shows which code path lacks the case.`
7. Work area, keeps and buffers:
   - `Fact: Keeps and buffers | Key files are buffers.nika (sources, escapes, decide_source), emit_keeps.nika (plan lookups) and emit_core_reads.nika (emit_core_receiver); nikaia check --tethers F.nika shows the plan.`
   - `Fact: Keeps and buffers | Keep::put lends read-only, so a struct that is put into a keep and then changed or moved by value is NK1343 (seen 2026-12-24, run of #3829).`
   - `Fact: Keeps and buffers | Still NK1343 at 2645cd94 (2026-12-24): views of a nested struct field, of a mut self result, of a value made in a lambda, and through ?. on an optional local.`
