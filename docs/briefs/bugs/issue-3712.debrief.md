1. **Most time:** the `lower-std`/build cycle and pre-push's expectations step (970 tests). The first pre-push run was cut off when the session ended, so it had to run again. The next biggest cost was `nikaia fmt` reformatting the old-style `if` heads in `check_compare.nika`: I had to rebuild the file as HEAD plus only my hunks, then re-lower.
2. **Looked up:** the issue's path `crates/nikaia-std/src/compiler/` is stale; the file is now in `crates/nikaia-compiler/src/`. I also found the earlier commit 296e3f6de with `git log -S` on the comment.
3. **Checks run:** the probe plus the `Foo` variant, probes with other built-in names (`Shared`, `Locked`, `TaskHandle`), the cycle, a fixpoint build, `test --known`, the filtered test and pre-push. Wasted: the first pre-push run (killed), and the old binary's first `lower-std` on a file `fmt` had changed, which I later reverted.
4. **One change:** builder.md should say to run `nikaia fmt` on a scratch copy and keep only your own hunks *before* the cycle, never on the tree's file.
5. **Issue gaps:**
   - `wrong I7`: the suspected `check_core_call_on.nika:426` was not involved; the cause was the struct-wins rule in `CheckComparable.named`.
   - `broke I7`: the issue did not name 296e3f6de, which brought in that rule and is the cause's origin.
   - `knowledge: Core | issue paths under crates/nikaia-std/src/compiler/ now live in crates/nikaia-compiler/src/ (#3660)`.
6. Fact: Core | `nikaia fmt` on a `crates/nikaia-compiler/src/*.nika` reformats unrelated old `if` heads, so run it on a scratch copy and paste back only your own hunks before the `lower-std` cycle, or the lowered names shift twice.
   Fact: Core | `commit.nika` refuses a report outside the repository (`Error: Outside`), so write report files under `docs/briefs/`.
   Fact: Lowering and lower-std | `CheckComparable` in `check_compare.nika` keys types by bare name, so a program's type that shares a std name (`Seen`, `Locked`, `TaskHandle`) collides with the std type; `container(name, args)` now separates them by how many arguments the type takes.
7. Fact: none
