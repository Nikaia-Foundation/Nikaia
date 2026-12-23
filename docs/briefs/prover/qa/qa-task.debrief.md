1. **Most time:** showing the red was already on `develop`: sysroot comparisons, building `origin/develop`'s compiler (6 min), then finding the outlining and trying three fixes.
2. **Had to look up:** that `callgrind-x86_64` is skipped in CI, how `perfgate` builds a row, and that the generated `perf.rs` sits under `target/perfgate/brc/target/nikaia/gen/`.
3. **Checks:** useful were the generated-Rust diff, the per-function callgrind diff, the three-row perf gate, Miri and the one test. Of little use were the CI job listing for past runs beyond showing the x86 skip, and the `inline(never)` and `inline(always)` variants.
4. **Best single change:** have the driver count a red perf row on `origin/develop` too and put that figure in `qa-input.txt`.
5. **Brief lacked:**
   - `rules-gap`: the red row's figure on `origin/develop`, and the last green figure on this lane.
   - `knowledge: Core | CI runs the perf gate on arm64 only, so the callgrind-x86_64 basis drifts on develop until a lane's short check meets it.`
6. `Fact: Core | A red perfgate row is settled first by diffing its generated Rust (target/perfgate/NAME/target/nikaia/gen/) against an older binary's: identical code means the cost is in std, a crate or the engine pin.`
   `Fact: Core | An older std builds under a newer compiler only with its winnow-grammar rev set to the compiler's, in both Cargo.toml files of the NIKAIA_SYSROOT copy.`
   `Fact: Core | scripts/check-unsafe-crates.sh updates the nightly toolchain, which may then lack miri (rustup component add miri rust-src), and rewrites crates/unsafe/task-block/Cargo.lock, stale on develop at 2de93955c: restore it before committing.`
7. `Fact: CI and caches | brc.nikaia callgrind-x86_64, 2026-12-23: baseline 16,120,481, origin/develop 094492322 counts 16,313,796 (+1.20 %), 53bfda55a counts 16,267,578 (+0.91 %, tolerance 1 %).`
   `Fact: CI and caches | Code added to task-block's Extend can stop LLVM inlining brc's collecting chain (aaa92735b, about 56k Ir); measure with nikaia run scripts/perfgate.nika -- --only brc.nikaia (2026-12-23, 53bfda55a).`
