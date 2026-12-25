1. **Most cost:** the `nikaia fmt` detour. It rewrote 565 lines of `emit_core_flow.nika`, so I spent about 6 turns checking HEAD's file, older binaries and other files before I kept HEAD's layout. After that came the lowering cycle, about 10 minutes.
2. **Looked up:** the emitter's throw branch was easy to find through `error::throwing`. Finding out that the checker already records each thrown value's type in `CheckFacts.thrown_types` (#3478), and that the emitter can read it as `self.facts`, took about 5 greps. A pointer to `emit_core_throw` and `thrown_types` would have saved them.
3. **Checks run:** the probe matrix (5 shapes) on the old binary, one lower-std/build/lower-std cycle, one extra fixpoint `lower-std`, the new test, the fails-before run, the winnow-grammar check, clippy, `cargo fmt` and pre-push. Wasted: the fmt comparisons, and one test run whose `error.message` was refused in a sum handler (that was my mistake).
4. **One change:** the Core fact "all compiler `.nika` are in fmt's style; `nikaia fmt` every one you change" is false today. It should say to check `nikaia fmt` on HEAD's copy first, and to keep only your own lines if it reformats the whole file.
5. **What the issue lacked:**
   - `rules-gap`: it said "find what the emitter writes" but did not name `emit_core_throw` in `emit_core_flow.nika` (the sum branch that picks `throwing(..)` or `.into()`). Still, the issue was good: the probe was exact and the expected output was right.
   - `knowledge: Core | the checker's thrown_types (id_of expr → type name) is reachable in the emitter as self.facts.thrown_types`.
   - Otherwise complete.
6. **Traps:**
   - Fact: Core | `nikaia fmt` at 2a0637d88 rewrites the indentation of `if` bodies after a broken condition in every compiler `.nika` (hundreds of lines per file), and `pre-push` checks only `cargo fmt`; so keep HEAD's layout and commit only your own hunk.
   - Fact: Core | In a function that fails with both its own error and `io::IoError`, `error` in a `catch` is the sum, so `error.message` is refused; a test should print a constant or `match error`.
7. **Work area:**
   - Fact: Errors and throws | a throw into a sum channel is emitted in `emit_core_throw` (`crates/nikaia-compiler/src/emit_core_flow.nika`, about line 2385); a package error must be wrapped in `nikaia_std::error::throwing(v, origin).into()`, because the sum has `From<Thrown<E>>` only, plus a bare `From<io::IoError>` (ee8f5dc0, 2026-12-19).
   - Fact: Errors and throws | the type of a thrown value no path or literal names comes from `CheckFacts.thrown_types`, filled in `check_core_expr_throw` (`check_core_expr.nika`); `contracts/throws.rs` reads it too (2026-12-19, ee8f5dc0).
