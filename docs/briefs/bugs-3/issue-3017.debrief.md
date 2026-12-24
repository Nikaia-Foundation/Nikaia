1. **Most time:** two build cycles. The first took 6 minutes and built nothing, because the old compiler refused my `match` on a `Ty?` (NK1205). I started the second before reading fmt's diff, then stopped it to undo the reformatting.
2. **Looked up:** ADR-views-v5 D18 and D21 (a `let mut` view of a place changes the place), the facts `mut_view_reads`, `lent_coalesces`, `view_derefs` and `text_slot_views`, and #4157's probe, which the issue told me to run but the prompt did not inline.
3. **Checks:** probe matrix on the old and new binary, the new test on both, six `--filter` runs, `lower-std` fixpoint, clippy, fmt and pre-push. Wasted: one whole matrix run on the unbuilt binary, and `cargo test --lib check_core`, which matched 0 tests.
4. **One change:** make the cycle in `builder.md` stop when the first `lower-std` reports a refusal. Today it goes on to build and lower again for nothing.
5. **Issue lacked:**
   - `rules-gap`: the issue says to run #4157's probe but does not carry it.
   - `knowledge: Lowering | A let mut through ?? becomes a &mut view only where check_core_stmt_mut_view records mut_view_reads, which emit_core_flow.nika writes as .as_mut().`
   - My report's `Issue: complete` missed the first point.
6. **Traps:**
   - Fact: Core | If the cycle's first `lower-std` prints a refusal, the binary stays the old one, so check its timestamp before reading any probe result.
   - Fact: Core | Run `nikaia fmt` on a scratch copy of `check_core_ops.nika` and `emit_core_flow.nika`, since it reshapes hundreds of lines you did not write.
   - Fact: Core | Stop your own background build by its process ID, never by `pkill -f`, which can hit another agent's `lower-std` in the shared checkout.
7. **Same area next** (new topic, views through `??`):
   - Fact: Views through `??` | Key files are `check_core_stmt.nika` (`check_core_stmt_mut_view`), `check_core_ops.nika` (`check_core_ops_coalesce`), `emit_core_flow.nika` and `view_changes.nika` (`vc_assign`).
   - Fact: Views through `??` | `nikaia test --both-settings --project tests/compiler --filter coalesce` ran 51 tests, all passing (2026-12-24, 3f5899b2).
   - Fact: Views through `??` | Still NK1343: a `mut` parameter given a whole new value while a view of it is used (2026-12-24, 3f5899b2).
