1. **Cost:** three background waits (build cycle; misuse probes with tests; clippy with pre-push). Also `nikaia fmt` rewriting about 40 old-shape blocks of `check_core_ops.nika`, so I redid my hunks from HEAD, and first-round probes that failed on my own slips (`ref String`, a missing `use std::collections`, `HashMap` without its module).
2. **Looked up:** ADR-279 D7 (a name as fallback is viewed where it stands); where `??` is typed (`check_core_ops_coalesce`) and lowered (`emit_core_flow.nika`), and the facts joining them; the `Or` impls in `crates/nikaia-std/src/index.rs`.
3. **Checks:** probes on the old and new binary, one build cycle, the new test in both settings, eight `--filter` groups, clippy, fmt, pre-push with expectations (1149 tests). Wasted: the separate `warnings.nika` run (pre-push repeats it), and a second clippy run because my `head` cut off the first one's result.
4. **One change:** builder.md should say that `nikaia fmt` on a pre-#2976 file is run on a scratch copy and only your own hunks carried over; its `git add -p` advice in Core is refused here.
5. **Issue lacked:**
   - `wrong I7`: it suspected the lowering of `??` over `?.0`; `name.strip_prefix("z") ?? ref name` fails too, because the checker recorded no view for the fallback.
   - `broke I6`: it named no ADR for the expected output; ADR-279 D7 is the one.
   - `knowledge: Lowering and lower-std | How a ?? fallback is lowered is decided by facts set in check_core_ops_coalesce (text_view_fallbacks, view_coalesces, lent_map_fallbacks); with none set the emitter writes .into().`
6. **Traps:**
   - Fact: Probes | After making a `??` or `let` answer a view, also probe changing the viewed place while the answer is still read: `vc_view_of` in `view_changes.nika` misses many forms and they end in NK1343.
   - Fact: Core | `nikaia fmt` on `check_core_ops.nika` rewrites about 40 blocks you did not touch (2026-12-25, before #4100), so format a scratch copy and take over only your hunks.
7. Fact: none
