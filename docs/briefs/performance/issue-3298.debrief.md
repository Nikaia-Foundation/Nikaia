1. **Most time:** waiting on callgrind. The drive.nika pair is 34 G instructions a run, about 40 minutes, and it held up the commit. Second: the binary-trees build against HEAD's std failed once, because the `git archive` copy lacked the workspace root.
2. **Looked up:** how `game.nika` builds a program (its `nikaia.toml`, `runtime.toml`, flags), and how to build against HEAD's std (`NIKAIA_SYSROOT` on a copy). The brief could have named both.
3. **Checks:** the crate's `cargo test` and clippy, a scratch stress binary, the compiler build, callgrind and `ru_maxrss` on 4 workloads, the new test under `--both-settings`, 12 test filters (64 programs) and pre-push. Wasted: the first old-std binary-trees build, which stopped on the missing workspace root.
4. **One change:** give *Measuring* a recipe for a before/after A/B of a library change in the sysroot. Build the "before" program against `git archive HEAD Cargo.toml Cargo.lock crates packages` with `NIKAIA_SYSROOT=X/crates`.
5. **What the issue lacked:**
   - `wrong I5`: binary-trees' 446.8 M names no setting; today's build with overflow checks on counts 564.9 M.
   - `knowledge: Measuring | Counting is also the compiler's own #[global_allocator] (crates/nikaia/src/main.rs), so a change to it is measured with check runs and no program build.`
   - Otherwise complete: the bars, files and ruled-out paths were clear.
6. Traps the next builder will meet:
   - `Fact: Measuring | A git archive copy used as NIKAIA_SYSROOT needs the root Cargo.toml and Cargo.lock beside crates/ and packages/, or nikaia build stops with "failed to find a workspace root".`
   - `Fact: Core | Running cargo in crates/unsafe/task-block rewrites its own Cargo.lock (the winnow-grammar rev); restore that file before committing.`
   - `Fact: Measuring | A program built from the checkout links the checkout's std whichever compiler builds it, so a std A/B needs the HEAD copy as the sysroot for "before".`
7. For the next builder in this area:
   - `Fact: Allocator | Files: crates/unsafe/task-block/src/classes.rs (Classes), lib.rs Counting; measure with valgrind --tool=callgrind target/fast/nikaia check --bounds scripts/gate.nika and compare totals.`
   - `Fact: Allocator | 2026-12-05, 5f184981b→87a467d9, fast profile: gate 1,216.3 M→944.9 M, game 728.2 M→568.6 M, drive 34,325 M→26,005 M, peak memory flat (drive 163.0→160.1 MB).`
   - `Fact: Allocator | 2026-12-05, 87a467d9: binary-trees depth 14 (opt 3, one unit, overflow checks on) 565.0 M, unchanged by Classes, since its boxes stay in the task block.`
