1. **Most time:** three full cycles (`lower-std` alone took 4m12s cold, 2026-12-24). One was a slip: my new struct `KeepsWay` with a `ref Expr` field in a returned list was refused. One was only for needless `.clone()`s that the warnings step found. The stale warnings census cost two more runs of about 4 minutes each.
2. **Looked up:** that NK2302 only fires in a file that writes `keep` (my first probes mixed that in), the two walks behind it (`literals_lend`), and why a list of view structs is refused.
3. **Checks:** probe matrix old against new (most useful, about 50 shapes), known defect, filtered `tests/compiler` (1688 passed, 1 timeout under load, passes alone), `it` keep/view, clippy, pre-push. Wasted: `cargo test -p nikaia-compiler --lib keeps` ran 0 tests, and I ran `it` keep/view twice because my grep cut off the result line.
4. **One change:** builder.md should say to run `pre-push.nika -- --only warnings` right after the first accepted `lower-std`, before the build and the long tests.
5. **Issue:**
   - `broke I7`: the named function was right, but the cause was not run in its other forms: `if`, block, `catch`, list, struct field, call argument, receiver.
   - `knowledge: Probes | A file that writes keep anywhere turns on NK2302 for every unmarked kept parameter, so probe a keeps defect once with and once without keep in the file.`
6. **Traps:**
   - Fact: Lowering and lower-std | A function returning `Vec[S]` where `S` has a `ref T` field of a non-text type is refused with NK2302 on purpose (`listed_struct` in views.nika), while `Vec[(ref T, X)]` is accepted.
   - Fact: Scripts | `warnings.nika -- --update FILE` on a compiler file lowers the census of the whole package, so check `git diff docs/warnings.baseline` before committing it.
   - Fact: Core | `cargo test -p nikaia-compiler --lib keeps` finds no tests; the walk is covered by `tests/compiler` and `--test it -- keep`.
7. **Same area (keeps):**
   - Fact: Keeps and views | A rule in keeps.nika about where a value goes asks each way out through `keeps_ways_out`, which covers `if`, `match`, blocks and `catch` (07ba00ad, 2026-12-24).
   - Fact: Keeps and views | `nikaia test --both-settings --project tests/compiler --filter keep --filter kept --filter lent --filter a_branch_put --filter a_parameter` runs 701 tests, all green at 07ba00ad (2026-12-24).
   - Fact: Keeps and views | The effect of 07ba00ad on the compiler's instruction count was not measured, so look there first if `check.drive` rises (2026-12-24).
