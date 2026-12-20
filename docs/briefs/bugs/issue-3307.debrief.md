1. **Most time:** waiting on builds. `lower_mine` took about 4 minutes and the full cycle (old-binary `lower-std`, build, new-binary `lower-std`) took about 15. The search itself was short. Rebuilding the Found's emit_walk rewrite was the only way to know whether the bug was still there.
2. **Looked up:** that the shape in check_visit already sits in HEAD (`check_visit_stmt_into`, added under #3324), which the history search turned up. Also that no old binaries are kept under `target/bins` (only 4 recent ones), so I could not bisect. The brief could have named the #3324 commit as a likely fix.
3. **Checks:**
   - Useful: the user-program probe, `lower_mine` with `$NIKAIA_OLD`, `cargo check --features compiler`, the cycle, clippy, the new test under both settings, the `lent_list_of_views` tests, `pre-push`.
   - Partly wasted: the extra build to confirm the fixpoint. "Compiles nothing" could have been read off the cycle itself.
4. **One change:** for an issue filed from a Found, the driver could list the commits since the Found's run that touch the suspected files (`buffers.nika`, `keeps.nika`, `emit_function.nika`), with their dates. A fix that already landed would then show up on turn one.
5. **What the issue lacked:**
   - `broke I5`: the Found gives no snippet of the failing tools rewrite, only prose ("visited_in_expr rewritten as ..."). I had to rewrite emit_walk again to reproduce it.
   - `wrong I7`: the cause "suspected buffers.nika keep plan / `kept_lifetimes`" was never checked. On HEAD the shape lowers with no keep, most likely since the #3324 commit (the lowering fix in `emit_function.nika`).
   - `knowledge: Probes | a defect that shows only in tools/ is reproduced by lower_mine on the edited tools file alone, without touching the tree, in about 4 minutes.`
6. Fact: Lowering and lower-std | `lower_mine.nika -- --exe $NIKAIA_OLD FILE` is the quickest check of whether a tools-only lowering Found still holds: read `target/lower-mine/.../lowered/FILE.rs` for `__keep`, then `cargo check -p nikaia-std --features compiler` after copying it in.
   Fact: Core | `target/bins` keeps only the last few HEAD binaries, so a fix older than about a day cannot be bisected without a forbidden second `target/`; name the likely commit by its subject and say it was not bisected.
7. Fact: none
