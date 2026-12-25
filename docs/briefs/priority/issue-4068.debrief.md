1. **Most time:** the bootstrap. The first `lower-std` failed, because it compiles std (with my changed `io.rs`) before it writes the new lowered `byte_line_cut`. That cost one wasted cycle plus seeding the lowered file by hand. Second: `nikaia fmt` rewrote three emitter files whole, so I had to rebuild them from HEAD plus my edits, which cost one more cycle.
2. **Looked up:**
   - How a step that fails two ways reaches a `catch`: `boxed_step_loops`, `ReadFailed`, `holds`/`opened` in `error.rs`, and the `From<ReadFailed>` impls in `emit_sums`.
   - That `io::Stdout` has no `write`.
   - That a catch arm `T(x)` needs a one-variant type (`process::Exit`).
   - Where the constant-argument check sits (`check_core_a_static_run`).
   - That `[build]` has no `opt-level` key.
3. **Checks:**
   - Useful: the probe matrix (timed walk, an inferred sum without `LineTooLong`, a computed cap), the fails-before run on `$NIKAIA_OLD` with HEAD's std, `test --std`, the spec tests, clippy, pre-push.
   - Wasted: the first cycle (bootstrap), the fmt round trip, and `cargo test -p nikaia-std --lib io::`/`error::`, which ran 0 tests.
4. **One change:** a builder-facts line on changing the signature of a runtime `.nika` function that `io.rs` calls: seed the lowered file once with `nikaia lower`, then run `lower-std`.
5. **What the issue lacked:**
   - wrong I5: the example uses `out.write` on `io::stdout()`, which does not exist, and its `catch` lacks `else` (NK1151).
   - rules-gap: the names of `io::LineTooLong`'s record and variant were not given.
   - knowledge: Core | a std step that throws two errors needs a Rust sum type plus `emit_sums` `From` impls and `error.rs` unwrapping.
6. **Traps:**
   - Fact: Core | `lower-std` compiles std before it lowers `runtime/*.nika`, so a changed runtime fn signature used from `io.rs` fails with NK1127/E0061 until `runtime/lowered/<file>.rs` is seeded once from `nikaia lower` (old `test` bodies stubbed).
   - Fact: Core | `emit_core_flow.nika`, `emit_stmt.nika` and `emit_sums.nika` are not in `nikaia fmt` style at HEAD (multi-line `if` bodies), so fmt rewrites the whole file; keep their style by hand.
   - Fact: Tests and the gate | a test program that ends with an uncaught error fails under `nikaia test`; show "fails without a catch" through a caller's `catch`.
7. **Work area:**
   - Fact: Measuring | the `[build]` table has no `opt-level` key; `nikaia build` gives a dev-profile user crate.
   - Fact: Measuring | `for line in io::byte_lines() { n += len }` over 100,000 lines of 25 bytes, io-method blocking: 288,392,594 Ir at ca0932841 and 295,099,377 at 22629c5a (2026-12-19).
