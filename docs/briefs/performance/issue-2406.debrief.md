1. **What cost the most:** making `Boxed` the type of every ADR-246 box. That broke the `*`-moves out of boxed fields: two lowered lines in `declared.rs`, plus `Stmt::Return(*value)` in the parser. It also broke 67 `Box::new` sites in the hand-written parser and AST code. The old binary could not emit the fix, so the first build only worked after I patched two lowered lines by hand. Next came measuring: `nikaia build` builds an unoptimised `dev` profile, and `cargo build --release` inside the generated project fails.
2. **What I looked up that the brief could have given me:** how `placed_in_block` keys are spelled; that `panics_expr` already reads them, so D13 needs no code; the `boxed_member` key format; where `--sharing` is assembled (Rust `contracts/sharing.rs` around `sharing.nika`); that a test pins `--sharing` with `NAME.sharing`; and the `[build.<target>] opt-level` manifest key.
3. **Checks:**
   - **Useful:** `lower-std`, its fixpoint, the build, the 12 filtered test programs, `it recursive_types:: copies::`, clippy, fmt, pre-push, valgrind/callgrind.
   - **Wasted:** `cargo test -p nikaia-std --lib boxed:: block::` (bad filter syntax, 0 tests); `--lib contracts::sharing` (0 tests); `cargo build --release` in the generated project; my first edit to the `it` assertion, where I guessed `placed` instead of reading the lowered text.
4. **The change that would have saved most:** builder.md could say: "changing the type the emitter writes for a field reaches the hand-written Rust parser and AST builders (`parser/mod.rs`, `check/host.rs`, `text_tiers.rs`) and every `*field` move. Build it in two stages: a hand patch of the lowered lines, then the fixpoint."
5. **What the issue lacked:**
   - `rules-gap`: no rule asks the issue to name where `Box` is written by hand in Rust outside `lowered/`.
   - `knowledge: Lowering | A custom box cannot be moved out of with `*` on stable Rust, so a `??` or move over a boxed field needs `nikaia_std::boxed::open`.`
   - `knowledge: Core | For callgrind, add `[build.x86_64-linux] opt-level = 3` to the program's `nikaia.toml`; `nikaia build` otherwise builds an unoptimised `dev` profile.`
   - Not verified: I ran only the filtered programs. Existing `.sharing` files for programs with recursive types now gain box lines, which the driver's suite will show.
6. **Traps for the next builder:**
   - `Fact: Core | `cargo test -p X --lib a:: b::` takes one filter; a second positional argument is refused.`
   - `Fact: Lowering | When an emitter change makes `lowered/` fail rustc and only the new binary can fix it, patch the failing lowered lines by hand once; the fixpoint `lower-std` rewrites them.`
   - `Fact: Core | `nikaia check --sharing FILE` prints the report a `NAME.sharing` file pins (drop the `Checked` line).`
