1. **Most cost: the bootstrap.** My new `bounds_walk.nika` code hit a lowering defect: `opt?.get(k) ?? continue` came out as a Rust `&i64` (NK1343). The fix was in `check_core_stmt.nika`, but the old binary could not lower `bounds_walk` until that fix was built into it. I got through with one hand-patched build of `lowered/bounds_walk.rs`, which `lower-std` then rewrote (the fixpoint holds). The rules say nothing about this case, and editing a lowered file by hand is close to what they forbid. I declared it under `Deviation:`.
2. **Looked up:** how `BoundsReturns`, `filled`, the plain re-proof and `bounding_measured` fit together; `Expr::SafeMethod` in `ast.nika`; the `.bounds` file format; and that `--bless` writes it.
3. **Checks run:** the issue probe under `--bounds` (3 of 3 proved); both new tests with `--both-settings`; filter groups returned, past_a_jump and found_fact; the fixpoint check; clippy on `-p nikaia-std`; pre-push; the old binary on both tests (both fail there). Wasted: the first cycle, which ran rustc on code the old binary could not lower.
4. **Builder.md change:** "A lowering fix that new `.nika` needs is built first. Until then, write the new code in a shape that lowers, rebuild, then go back to the intended form." `commit.nika` should also allow a fix commit with an intermediate `LOWERED_DIGEST`. As it stands, the fix shares the #3008 commit, against the own-commit rule; this is in `Deviation:`.
5. **What the issue lacked:**
   - complete for the issue itself.
   - `knowledge: Lowering | the runtime std's lowered files (abort_lines.rs) change when a bounds proof gets stronger, so they belong in the commit.`
6. Facts:
   - `Fact: Lowering | `o?.get(k) ?? <jump>` on a map of numbers was refused before df518898 (NK1343, rustc `&i64`); `check_core_stmt_a_get` decides which reads past a jump are copied out of their view.`
   - `Fact: Core | commit.nika refuses a change to a `lowered/` file unless `lowered.rs` is listed, and `lowered.rs`'s one `LOWERED_DIGEST` covers the whole set, so a lowering fix cannot be its own commit while another lowered change is open.`
7. Facts:
   - `Fact: Ledger and bounds proofs | found return facts live in BoundsReturns (bounds_walk.nika): filled (#2826), fixed (#3008, constant length), proved in bounding_return_lengths, stated in bounding_measured; df518898, 2026-12-05.`
   - `Fact: Ledger and bounds proofs | measure: `target/fast/nikaia check --bounds FILE`; #3008 probe 3/3 indexes proved at df518898 (was 1/3), 2026-12-05.`
