1. Most time went to two cold `lower-std` runs (about 221 s and 147 s), plus the wait for the before run to end before I could build. The code reading took few turns.
2. Things I looked up that the issue could have given:
   - the cold-run recipe: a fresh `NIKAIA_LOWER_CACHE_SALT` plus `--sysroot` on a `git archive` copy laid out as `X/crates` with `packages` beside it;
   - the fact that `sysroot_lowered_key` hashes only each file's basename and bytes, so keys from two different directory spellings match.
3. Checks run:
   - before/after cold `lower-std`, with `diff -r` against HEAD's copy;
   - `cargo build`, `cargo fmt`, clippy, the `sysroot::` unit tests;
   - `pre-push`, and both red expectations re-run on `$NIKAIA_OLD`.

   The wasted one was the `pre-push` expectations step: it ran about 976 test programs for a change that only touches `lower-std`, and 2 of them were already red on `develop`.
4. The one change: builder.md could ship `cold.sh`, a script that runs a cold timed `lower-std` on an archive copy. Each measuring run rebuilds it from the Measuring facts.
5. Issue: `complete`. It held the cause (traced), the code path, the figures and the test. One item: `knowledge: Lowering and lower-std | the lowered-elsewhere-ledger-v1 key and lower_std's tools-modules key use the same tools_inputs, so storing the ledger under it after write_proofs matches the lookup exactly`.
6. Traps:
   - Fact: Core | `pre-push`'s expectations step runs every `tests/compiler` program with a `.stderr`/`.stops` for any staged `crates/nikaia/src/*.rs`, even a `lower-std`-only change; a red one there is checked on `$NIKAIA_OLD` before it is called yours.
   - Fact: Measuring | a cold timed `lower-std` that writes nothing into the checkout is `cp -a` of a `git archive HEAD crates packages Cargo.toml Cargo.lock` copy, then `NIKAIA_LOWER_CACHE_SALT=<fresh> NIKAIA_LOWER_TIMES=1 BIN lower-std --sysroot COPY/crates`; `diff -r` of its `crates/` against the archive shows whether the output changed.
7. Work area: Measuring, `lower-std` cost.
   - Fact: Measuring | key file for `lower-std`'s package loop and ledger reuse: `crates/nikaia/src/sysroot.rs` (`lower_std`, `lower_package_in_book`, `lowered_elsewhere_ledger`).
   - Fact: Measuring | cold `lower-std` at 215046c17, 4 cores, 2026-12-20: 221.2 s before #4261, 147.0 s after it (3b2c6f05); the compiler package's ledger takes 72.2 s, its `files` phase 40.9 s.
   - Fact: Measuring | the ledger's `panics` pass is the next hot spot (2026-12-20, 3b2c6f05): 26.5 s of the compiler package's ledger, 19.9 s of the logic package's 22.3 s.
