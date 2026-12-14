1. **Most time:** the `lower-std` cycles, three of about 9 minutes each: the bootstrap through a symlink, the fixpoint, and a third after comment-only `.nika` edits. Next came finding fake sysroots in the tests one failure at a time: 10 fixtures needed `nikaia-std/src` beside the compiler, and one needed a dependency path one level shallower.
2. **Looked up that the brief could have handed me:**
   - ADR-338 D2 for the crate name.
   - `sysroot_tools_dir` / `SYSROOT_COMPILER` in `sysroot_cache.nika`, the only place that decides the path.
   - `drive_lowered_dirs` in `drive.nika`.
   - The two feature-gated parts outside the compiler module: base85n in `hash.rs` and the install in `rt/mod.rs`.
3. **Checks:**
   - Useful: `cargo check` of the new crate first (it settled the "what isn't `pub`" measurement in one minute), the touched `it` tests, about 35 program tests, `pre-push` (it caught the stale `derived` ledgers), and the three HEAD-copying tests after the commit.
   - Wasted: the third `lower-std` after comment-only edits, and the first run of the three HEAD-copying tests before the commit, which cannot pass then. The workspace clippy also stopped at std's already-red `table.rs`, so I had to rerun it with `--no-deps`.
4. **Change to builder.md:** "A move of a lowered package: bootstrap `lower-std` once through a symlink at the old path, then build, then run it once without the symlink; do comment edits before the first `lower-std`."
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue that moves files to list the test fixtures that build a fake sysroot (`grep -l 'nikaia-std/src/compiler' tests/compiler/tests`).
   - `knowledge: Lowering | the lowered compiler code already names std only as nikaia_std::, so moving it to another crate needs no change to the emitter.`
   - `knowledge: Core | a program's std lock gains every non-optional std dependency, so a std crate dependency only the compiler uses must stay optional behind a feature the compiler crate turns on.`
6. Traps the next builder will meet:
   - `Fact: Core | clippy -D warnings on the workspace is red on develop from crates/nikaia-std/src/runtime/lowered/table.rs (3 deref_addrof, 2026-12-14); lint your crates with --no-deps -p nikaia-compiler -p nikaia.`
   - `Fact: Core | a comment edit in packages/logic/src/main.nika or tests/page-examples/src/main.nika makes pre-push "derived" red; run nikaia build in that directory and commit its nikaia.derived and nikaia.lock.`
   - `Fact: Lowering | tests/compiler program tests that pass a fake sysroot to lower-std (--sysroot) must create both nikaia-compiler/src and nikaia-std/src, or lower-std exits 1.`
7. For the next builder in this area:
   - `Fact: CI and caches | the compiler's Nikaia is crates/nikaia-compiler (nikaia_compiler::), and the rlib cache key hashes crates/nikaia-std/** with no exclusion (#3660).`
   - `Fact: CI and caches | rebuild of nikaia after touching std hash.rs: 24.5 s before, 22.8 s after; after touching the compiler's lowered.rs: 23.6 s before, 19.3 s after (fast profile, 2026-12-14, b84d3b827 → 91380593).`
