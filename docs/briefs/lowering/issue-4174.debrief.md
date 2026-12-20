1. **What cost the most:** the first build. It passed `[&published, library]` to the `found` walks and so dropped `own`. It took a full cold `lower-std` comparison to see the damage: 2554 book questions changed and `panics` got slower. Next came the book diff to find that `proven_taken` re-proves every unit when the per-ledger question hash differs. Each cold `--sysroot` measurement run took about 3–4 minutes, and I needed three of them.
2. **What I looked up:** both callers of `published_of` in `panics.rs` (the issue named only `proven_for_lowering`). I also looked up `asked_of`/`ledger_hashes` in `bounds.rs` and `proven_taken` in `emit/mod.rs:980`, which the lowering compares against. Last was the WALK_VERSION x.y rule, which I only found when the pre-push `walk-version` step went red.
3. **Checks:**
   - Useful: build, `lower-std` and its fixpoint, the 17 ensures/requires tests with `--both-settings`, clippy, `cargo test --lib bounds::`/`contracts::`, pre-push, and old- and new-binary uncached runs on git-archive copies, whose `crates/` I diffed.
   - Wasted: one `cargo test` call with two module filters, which printed nothing, and the measurement run of the buggy first build.
4. **Brief change that would have saved the most:** the issue should say that the ledger list goes into the proof question's hash (`bounds.rs asked_of`), and that the lowering's `proven_taken` must get the same question back. Then a list change has to keep that hash the same.
5. **What the issue lacked:**
   - `broke I4a`: its reader check listed only the `bm_*` readers. It missed the second `published_of` use (the `found` walks) and the question hash in `asked_of`.
   - `knowledge: Ledger and bounds proofs | changing the walk files without raising WALK_VERSION fails pre-push walk-version`.
6. **Traps for the next builder:**
   - `Fact: Ledger and bounds proofs | bounds.rs asked_of hashes each ledger of the list separately, and emit/mod.rs proven_taken compares that question with the lowering's [published, std]; a different list shape re-proves every unit silently, so diff nikaia.proofs after the change.`
   - `Fact: Core | cargo test --lib with two module filters can print nothing; run one module filter per call.`
7. **For the next builder in Ledger and bounds proofs:**
   - `Fact: Ledger and bounds proofs | key files: prove_run.nika (published_only, prove_with_published), contracts/panics.rs infer, bounds.rs asked_of/ledger_hashes, emit/mod.rs proven_taken.`
   - `Fact: Ledger and bounds proofs | measure: NIKAIA_LOWER_TIMES=1 target/fast/nikaia lower-std --sysroot on a git-archive copy, cold.`
   - `Fact: Ledger and bounds proofs | 2026-12-19, 4 cores, compiler package panics: 33.301 s at HEAD ec9a47d5d, 29.394 s at 0ff8403f.`
   - `Fact: Ledger and bounds proofs | 2026-12-19, compiler package ledger: 74.380 s at HEAD ec9a47d5d, 70.757 s at 0ff8403f.`
   - `Fact: Ledger and bounds proofs | 2026-12-19, std panics: 33.331 s at HEAD ec9a47d5d, 31.682 s at 0ff8403f.`
