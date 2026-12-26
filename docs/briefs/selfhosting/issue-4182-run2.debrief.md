1. **Most turns:** collecting the facade's names. The tests reach internals in three ways: full paths, brace imports, and module aliases (`use nikaia::check;` and then `check::X`). Names that appear only in comments also matched my grep. Two rounds of `cargo check` sorted out which names really exist.
2. **Looked up:** the run 1 report (`issue-4182.md.report.md`), which says items 1 and 2 are already built; the brief did not say. I also looked up how `tests/it` is laid out (one binary from `main.rs`) and counted how often tests use each `nikaia::<module>`.
3. **Checks:**
   - Ran: `cargo check --tests`, which caught every bad import; clippy `--all-targets`; four `it` modules; `pre-push`; one expectations test on `$NIKAIA_OLD`.
   - Wasted: none really. `pre-push` ran the expectations step only because `lib.rs` was staged. That step tests compiler output, which a module of re-exports cannot change.
4. **Brief change:** say in the brief which items earlier runs built and which wait for an open issue ("items 1-2 done, 3-4 wait for #4199, build 5"). I had to dig that out of the run 1 report.
5. **What the issue lacked:**
   - `rules-gap`: *Done when* says net Rust must not grow, and the amendment allows only +55. Neither counts the facade item 5 orders, which is about 160 lines of Rust.
   - `rules-gap`: the amendment does not say whether "every internal name" means all 24 modules or only `check`/`contracts`/`emit`. I took all 24.
   - `knowledge: Core | rustc does not warn about an unused pub use, so a facade's dead re-exports have to be found by grepping the test code.`
6. **Traps:**
   - Fact: Core | With any `crates/nikaia/src/*.rs` staged, pre-push runs the expectations step, which takes minutes; its failures on `develop` (`let_moved_read_again`) are not yours.
   - Fact: Core | A name a test uses through a module alias (`use nikaia::contracts::sync;` then `sync::check`) is easily confused with `std::sync`; let `cargo check --tests` decide.
7. **Next builder in this area:**
   - Fact: Moving Rust into Nikaia | The tests in `crates/nikaia/tests` reach internals only through `crates/nikaia/src/testing.rs` (2026-12-20, 78a93bea); a block that moves a name re-points its line there, and `cargo check --profile fast -p nikaia --tests` verifies it.
   - Fact: Moving Rust into Nikaia | `testing.rs` holds 162 lines of re-exports (2026-12-20, 78a93bea); count them in a block's net Rust.
