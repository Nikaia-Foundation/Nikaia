1. **Most time:** the `fast` compiler build took 5.5 minutes. The other cost was `check-unsafe-crates.sh`: its first run stopped because `cargo-miri` was not installed for nightly. Its piped `exit 0` hid that, so I needed a second full run after installing Miri.
2. **Looked up:** where CI checks std. The brief named the "CI and caches" facts section, but it was not in my prompt, so I read `nikaia.yml`, `stage.yml` and `suite.yml` to find the lint job. I also read `byte-window`'s `limit` to pick a `CLOSED` value that still closes every window on 32-bit; the issue left that choice open on purpose.
3. **Checks run:**
   - wasm `cargo check` after the change, and again on a `git archive` copy of HEAD to confirm it failed before;
   - `check-unsafe-crates.sh` on both crates, with Miri;
   - clippy on `nikaia-std`;
   - the `fast` build;
   - a print probe;
   - pre-push (964 expectation tests).

   Wasted: the first unsafe-crates run without Miri. The fails-before copy was arguably redundant, since the issue had already measured it.
4. **Change to builder.md:** "A change to `crates/unsafe/` runs its Miri check: install it first with `rustup toolchain install nightly --component miri --profile minimal && cargo +nightly miri setup`."
5. **What the issue lacked:**
   - It was complete for the work itself.
   - `rules-gap`: the driver's comment flagged #4148 as a possible missing `Needs`. It is not a dependency (it is the refusal that comes after this issue), and no rule tells an issue to say that a named issue is not a dependency.
   - `knowledge: CI and caches | std's cheap per-push Rust checks live in nikaia.yml's lint job (fmt, badges, clippy), and the unsafe crates' Miri runs only in stage.yml.`
6. Fact: Core | `scripts/check-unsafe-crates.sh` needs nightly with Miri installed (`rustup toolchain install nightly --component miri --profile minimal; cargo +nightly miri setup`), and stops at the first crate without it.
   Fact: Core | Give a target-only Rust flag through `CARGO_TARGET_<TRIPLE>_RUSTFLAGS`, not `RUSTFLAGS`, so the host build's fingerprints and cache stay valid.
7. Fact: CI and caches | The wasm check of std is the step "std checks for wasm32-unknown-unknown" in `nikaia.yml`'s lint job: `cargo check -p nikaia-std --no-default-features --features reentrancy-check --target wasm32-unknown-unknown` with `CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS='--cfg getrandom_backend="custom"'`. It passes at bbcad31a (2026-12-19), with two warnings, in checked-text (`lib.rs:331`, unused `c_char`) and child-usage (`cap.rs:68`, unused `command`).
   Fact: CI and caches | A cold wasm check of std on a fresh target dir took about 1–2 minutes (2026-12-19, HEAD a48801ac1); a warm one took 0.08 s.
