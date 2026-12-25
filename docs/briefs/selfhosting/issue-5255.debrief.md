1. **Most time:** the build cycle (old `lower-std`, build, new `lower-std`) and the final check run, both in the background. Finding the cause took about four calls, one of them spent reading `check_core_flow.nika`, where the issue pointed.
2. **Looked up:** the body of `Ty::fits` and `open_integer_fits` in `ty.nika`, and the format of `tests/compiler/tests/known/`. I ran ten probe shapes to see which fail.
3. **Checks:**
   - Useful: the probes, `test --known`, the new test in both settings, `--filter catch` (87), `--filter never` (29), and pre-push with 1155 expectations.
   - Wasted: `cargo test -p nikaia-compiler --lib ty::` matched 0 tests. Clippy ran twice, because I cut its first output with `head` and lost the result. `warnings.nika` ran alone and again in pre-push.
   - Not checked: I didn't look inside `tests/it/units/` for tests of `ty` beyond a file-name search, which found none.
4. **One change:** `builder.md` could say to run clippy as `cargo clippy … >FILE 2>&1; echo $?`, since the build's own warnings fill a filtered `head`.
5. **Issue:**
   - `wrong I7`: it suspected the end of the `catch` check in `check_core_flow.nika`. The cause was `Ty::fits`, which asked for an open integer before `never`.
   - `broke I7`: it named only `return` arms. `break`/`continue` arms, a `match` in the handler and a `let n: i32` failed too.
6. Traps:
   - Fact: Core | `cargo clippy` prints unused-dependency and unused-rule warnings even when it passes, so judge it by its exit code, not by filtered output.
   - Fact: Probes | A `let mut total = 0` changed only by `+=` can still have the type `OpenInteger`, which messages print as `i64`, so a refusal naming `i64` may concern a number whose type is still open.
7. Fact: none
