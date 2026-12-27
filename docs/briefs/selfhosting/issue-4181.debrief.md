1. **Most time:** checking m6 (describing `orchestrator::cache` in `crate.contracts`). `nikaia check` fails on `crates/nikaia/src` (path resolves to `nikaia-compiler/src/src`). A scratch copy draws NK1117, because the own-Rust heads exist only under `lower-std`. Each check therefore cost a full lower-std/build cycle, whose first `lower-std` alone ran over 4 minutes. Sorting the six items into buildable vs. kind 2 also took many reading turns.
2. **Looked up:** what already exists for each item:
   - m3: `process::run(within:)` already uses `process_group(0)` (`crates/nikaia-std/src/process.rs`).
   - m2: `Vec::par_iter` already takes `limit:`.
   - m5: ADR-345 (`process::exit` ends `main` with the code).
   - m4: ADR-cli-v1 D9-D12 (decided, not built).
   - m1: `comptime` cannot read the environment (NK1152).
   - Also: the crate-level clippy allow list in `crates/nikaia/src/lib.rs`, and the Part III 15.2 type mapping (String → `Text`).
3. **Checks run:** lower-std cycle, its fixpoint, `cargo fmt`, clippy, `nikaia fmt` on a copy, the `cache_prune` test (`--both-settings`), the `sysroot::` drift test (7 min) and pre-push. Wasted: the scratch mirror check (NK1117, does not represent the package) and `nikaia check` in the real directory.
4. **One change to save the most:** the brief should say per item whether it is decided and what already exists, for example "m3: `run(within:)` has the group, spawn does not; m5: `process::exit` covers it". That would have saved about 30 survey turns.
5. **What the issue lacked:**
   - `broke I3`: m4 is a compiler feature (ADR-cli-v1 D9), not a platform primitive, mixed into a primitives issue.
   - `broke I6`: m1 and m3 need a design choice (env form and NK code; group option vs. new fn) but are not marked as decisions.
   - `wrong I7`: m2 and m5 are written as gaps, but `par_iter(limit:)` and `process::exit` (ADR-345) already cover most of them.
   - `knowledge: Lowering | a lowered crates/nikaia fn that throws returns Thrown<E>, which anyhow does not take; map it with thrown.split().0, as fmt.rs does`.
6. **Traps for the next builder:**
   - `Fact: Lowering | crates/nikaia/src/*.nika cannot be checked with nikaia check (nikaia-compiler/src/src) nor in a scratch copy (NK1117 for own-Rust heads); only a lower-std cycle checks it.`
   - `Fact: Lowering | a new lowered file in crates/nikaia may draw needless_borrow, redundant_closure or unnecessary_unwrap; allow them in the crate-level list of crates/nikaia/src/lib.rs (done in 157a36f6).`
   - `Fact: Core | commit.nika reads trailers only from the lines under Attribution:, so a trailer written on the Attribution: line itself is dropped.`
7. **Next builder in this area (crate moves):**
   - `Fact: Moving crates/nikaia | the covering test for the cache move is tests/compiler/tests/cache_prune_counts_a_rust_library_cargo_directory.nika, and the drift test is it sysroot::the_committed_rust_is_what_this_compiler_lowers (429 s, 2026-12-20, 157a36f6).`
   - `Fact: Moving crates/nikaia | orchestrator::cache is described in crates/nikaia/contracts/crate.contracts since 157a36f6 (2026-12-20); a cache call from .nika needs no new entry.`
