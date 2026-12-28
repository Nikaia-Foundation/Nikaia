1. **What cost the most:** the build. The first background cycle was cut off by the interrupted session, and the rerun failed at link time. `rust-lld` reported undefined hidden `anon.*` symbols from a stale `libnikaia` rlib. Deleting `target/fast/incremental/nikaia-*` did not make cargo rebuild it; touching `crates/nikaia/src/lib.rs` did. That cost about 6 turns and two rebuilds.
2. **What I looked up:**
   - how a package's own Rust is laid out (`tests/compiler/own_rust/demo`, `crate.derived` holds the sha256 of each source)
   - the exact `.stops` line format
   - spellings I first got wrong: `String()` not `String::new`, `is_empty()` not `len() > 0`, `text::parse_i64`
   - that a pid read from a file draws NK1308 when passed to `process::run`, and the String is moved (NK2105) unless passed as `f"{pid}"`.
3. **Checks:**
   - Ran: the four new tests (`--both-settings`), the `par_iter` filter (31/31), the `std_process_spawn` filter (3/3), the `lower-std` fixpoint, `cargo fmt`, clippy and `pre-push`.
   - Wasted: `cargo test -p nikaia-std --lib` (it has no unit tests), and `pre-push` run before anything was staged (it only reports "skipped").
   - My first draft of the process test drew two type errors, found only on its first run. One `nikaia check` before writing the `.stdout` would have caught them.
4. **One change:** builder.md should say how to recover from a link failure in the shared `target/`: touch the crate's `lib.rs`; deleting the incremental directory does not force a rebuild.
5. **What the issue lacked:**
   - `knowledge: Core | a test of a package's own Rust copies tests/compiler/own_rust/<pkg> into fs::scratch() and runs nikaia test there; crate.derived holds the sha256 of each Rust source.`
   - Otherwise complete: ADR-host-primitives-v1 settled m1-m3 well.
6. **Traps:**
   - `Fact: Core | a cargo link failure with undefined hidden anon.*.llvm symbols comes from a stale rlib; deleting target/fast/incremental is not enough, touch the crate's lib.rs and build again.`
   - `Fact: Syntax gaps | a value read from a file and passed to process::run draws NK1308; parse it to i64 and pass f"{n}".`
   - `Fact: Lowering | a new option on a std function goes at the end of its std.contracts signature and of the Rust parameters, because named options are lowered by position.`
7. **For the next builder in this area:**
   - `Fact: Platform primitives | the files are crates/nikaia-std/{std.contracts,src/process.rs,src/par.rs}, the par_iter emission in crates/nikaia-compiler/src/emit_core_calls.nika (around line 3750), and build constants in crates/nikaia/src/build_env.rs, described in crates/nikaia/contracts/crate.contracts (2026-12-20, 8743a77c).`
   - `Fact: Platform primitives | at limit: 1 the par_iter walk runs on the caller's thread, so stack_bytes is only checked there (2026-12-20, 8743a77c).`
