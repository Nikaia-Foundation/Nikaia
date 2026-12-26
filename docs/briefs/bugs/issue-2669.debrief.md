1. **Most cost:** working out why rustc refused the run lambda at yes. I wrote the Rust by hand in several shapes (r.rs, r3.rs) before I found that owned captures (`async move` over clones) avoid "Send not general enough". The changed-capture case (m3) took more turns, and none of the shapes I tried got past rustc.
2. **Looked up:** how a pausing kept lambda lowers (`Kept(Arc::new(move |x| Box::pin(async move ..)))`), how a run lambda lowers (`async |..|` passed as `&mut impl AsyncFnMut`), where `run_lambdas` and `changing_lambdas` are filled (check_core_args, check_lambdas), and where `emit_arg_future` and `emit_flow_kept` live. The brief could have named those two emitter functions.
3. **Checks:** the probe matrix m0–m7 on both binaries, the cycle with its fixpoint, `--filter kept_lambda` and `--filter in_both_settings` with `--both-settings`, the fails-before run on the old binary, fmt, clippy and pre-push. None was wasted. The hand-written Rust for m3 was the costly part, but it is what showed the gap is a decision.
4. **Change that would have saved most:** builder.md (or Core) should say that a capture with a region inside a pausing kept lambda is refused at yes by the rustc limit, and that owned clones are the known way past it. That would have cut out most of the Rust experiments.
5. **What the issue lacked:**
   - `knowledge: Lowering | A run lambda lowers to a borrowing async closure, and at yes inside a pausing kept lambda rustc refuses it ("Send not general enough") unless its captures are owned.`
   - `rules-gap`: the issue did not say whether a run lambda that changes a capture is in scope. It was not, and stays open as a Found.
6. Traps the next builder will meet:
   - `Fact: Lowering | At user-parallelism=yes, a closure future that borrows a local inside an Arc'd async kept lambda draws NK1343 "Send not general enough"; clone the captures into an async move closure, which works only for captures the lambda does not change.`
   - `Fact: Core | pre-push.nika checks what is staged, so stage only your files for it and unstage them with git restore --staged before commit.nika.`
7. `Fact: none`
