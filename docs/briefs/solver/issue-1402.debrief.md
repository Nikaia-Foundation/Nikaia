1. **Most cost:** the bootstrap and the interruption. The new `derived_taken` used `xs[k] ?? { …; break }`, which the old binary lowers to E0507, so the first cycle's build failed. I had to fix the defect, hand-patch the lowered line and the `lowered.rs` re-exports, and run two re-proving `lower-std` cycles (about 10 minutes each). A foreground wait loop then killed the session, and a cycle was lost.
2. **Looked up:** how the per-file proofs are driven: `bounds.rs` `proven_asked`/`question_of`/`LEDGER_PROOFS`, `panics.rs` `infer` (only "worth" units are proved there), and `BoundsBeside`. The `--bounds` output shapes, and the `LOWERED_DIGEST` algorithm in `lowered_digest_names_its_set.nika`.
3. **Checks:** the probe on the old binary, `check --bounds` on a scratch package, 14 tests with `--both-settings`, clippy, `cargo fmt`, pre-push twice, and a `lower-std` fixpoint check. Wasted: the `lower-std --bounds` measurement, killed after about 20 minutes with no output, and `nikaia fmt` on six files, which I had to undo.
4. **One change:** builder.md should say that a separate defect-fix commit needs its own `LOWERED_DIGEST`. Give the recipe: `git archive` HEAD's `lowered/`, copy in the fix's lowered file, sha256 as the test does, and stage `lowered.rs` under `Partial:`.
5. **The issue:**
   - `broke I7`: the Found's cause ("needs a package-level walk order") was not marked traced or suspected.
   - `knowledge: Prover | per-file proofs are reused across check, ledger and lowering by question_of's hash, so any new cross-file input must be stored per unit and hashed there.`
6. **Traps:**
   - Fact: Core | `nikaia fmt` from the current binary re-indents multi-line `if` conditions in committed compiler files, so format only your own lines (`git diff -w`, restore, `git apply --ignore-whitespace`).
   - Fact: Core | Splitting a defect fix into its own commit breaks `lowered_digest_names_its_set` unless that commit's `lowered.rs` carries the digest of its own lowered set.
   - Fact: Lowering | A new `pub fn` in a compiler `.nika` reaches Rust only through `lowered.rs`'s `pub mod` re-exports, which `lower-std` writes; a bootstrap build may need them added by hand.
7. **Work area (Ledger and bounds proofs):**
   - Fact: Ledger and bounds proofs | Cross-file D11 is `bounds_offered`/`derived_across`/`derived_taken`/`derived_waves` (`bounds_derived.nika`), run in waves in `contracts/panics.rs` `infer` and handed to each proof by `bounds.rs` `set_across`/`across_of`.
   - Fact: Ledger and bounds proofs | With it, re-lowering std after 647579b2 dropped checks in `views.rs`, `sv_sat.rs`, `logic_smtlib.rs`, `proofs_book.rs`, `check_access.rs` and `check_consts.rs` (195+/38− across 13 lowered files, 2026-12-15).
