1. The warnings run cost the most. Each `scripts/warnings.nika` run on the compiler tree took about 3 minutes, and I ran it three times. The first time it printed only counts, so I had to map each warning to the batch's added lines by script. Two fixes landed on the wrong line, because the warning is reported at the `fn` head, not at the parameter.
2. I had to look up three things the brief could have given me.
   - A bare `warnings.nika` run with no path counts 0 files. It needs one compiler `.nika` path, which then counts the whole compiler tree.
   - A warning on a multi-line `fn` is reported at the `fn` line, not at the offending parameter.
   - The input names the failing files with counts but not which lines are new. Only the diff against `origin/develop` shows that.
3. Checks run:
   - `warnings.nika` three times (needed).
   - `lower-std` twice (needed).
   - One cargo build, which confirmed the fixpoint.
   - `commit.nika` dry-run, then the real commit.
   - I skipped `nikaia fmt`, clippy and `pre-push`. I only changed `ref` and `.clone()` tokens, so no Rust changed. That skip is a gap I am noting, not a check I ran.
   - Nothing was wasted except the first `warnings.nika` run with no path, which counted 0 files.
4. Add one line to the QA brief: on a `warnings` red, run `warnings.nika -- crates/nikaia-compiler/src/bounds_walk.nika > out`, then keep only the warnings on lines the batch added. Better still, have `warnings.nika` print only the warnings on lines changed against `origin/develop`.
5. `rules-gap`: the input lists whole-file census overflows (for example, ten `bounds_walk.nika` lines of which only 2 were new). It should say which warnings the batch added. No rule asks for that.
6. Facts:
   - Fact: Scripts | `warnings.nika` with no path counts 0 files; pass one compiler `.nika` path to count the whole compiler tree (about 3 minutes).
   - Fact: Scripts | A warning on a multi-line `fn` is reported at the `fn` line, not at the offending parameter. Find the parameter in the signature.
   - Fact: Scripts | In `check_simd`'s `match elements_key`-style arms, a `key =>` binding is non-null, so `key ?? ""` draws NK1216. The warning shows at the `match` line, but the `??` is a few lines below.
   - Fact: Core | Dropping `ref` from a `String` parameter changes the lowered output. Re-run `lower-std` and commit the lowered files with it.
7. Fact: Ledger and bounds proofs | `bounds_walk.nika` is about 18k lines. A `lower-std` after a `bounds_*.nika` change took under 10 minutes on 2026-12-21, at commit ab188199's parent, and the second run was a no-op.
