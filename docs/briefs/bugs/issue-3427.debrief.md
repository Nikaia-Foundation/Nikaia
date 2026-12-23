1. **What cost the most:** `nikaia fmt` on `prover_walk.nika` rewrote 432 lines, because HEAD is not in fmt's style. I killed that cycle and rebuilt my hunk by hand. Second, `LOWERED_DIGEST` covers both of my changes, so the first commit was refused. A rerun of `lower-std` (about 8 min) with HEAD's `prover_walk` back in place gave that commit its own digest.
2. **What I looked up:** in `bounds_body.nika`, which helpers give the names a call, lambda or task may change (`untracked_in`, `pinned_in`). In the emitter, that a `mut` parameter is a `&mut T`, so a write needs `*` (`changes_in_place`). I also checked which ADR decision covers a write through a `mut` parameter (ADR-views-v5 D3); a bad citation turned adr-refs red.
3. **Checks:** I ran `lower-std` with the old binary, the build, the fixpoint `lower-std`, the 3 new tests with `--both-settings` (each also on the old binary), clippy and pre-push. Wasted: the cycle `fmt` spoiled, and pre-push once more after adr-refs was red. The `mut self` probe was needed, but it only showed that half already held.
4. **One change that would save the most:** builder.md should say that several commits touching `lowered/` each need their own `lower-std` run to get their own digest. Better still, plan them as one commit, or put the separate defect fix first and lower it alone.
5. **What the issue lacked:**
   - `knowledge: Lowering | a proved compound assignment to a mut parameter wrote "x = proven::sub(*x, ..)" (NK1343); any prover change that makes mut parameters provable hits it`.
   - `wrong I7`, a minor one: the `mut self` half already proved on HEAD through #3425's `stays` filter.
6. **Traps for the next builder:**
   - Fact: Core | `nikaia fmt` on an unformatted compiler `.nika` such as prover_walk.nika rewrites hundreds of lines, so write your hunk in fmt's style and never fmt the whole file.
   - Fact: Core | `--bless` does not create a new test's `.stdout`/`.stderr`; create an empty file first, then bless.
   - Fact: Core | commit.nika refuses a commit touching `lowered/` without `lowered.rs`, and LOWERED_DIGEST covers every lowered file, so a second commit on lowered files needs its own `lower-std` state.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | parameters become prover names in `prover_walk.nika` `prover_function` (the `for arg in args` loop); a `mut` parameter is guarded by `untracked_in`/`pinned_in` from `bounds_body.nika` (986ad86ee, 2026-12-15).
   - Fact: Ledger and bounds proofs | `lower-std` after changing only `prover_walk.nika` took about 8 minutes, and `nikaia.proofs` did not change (2026-12-15, run before 09a2681d1).
