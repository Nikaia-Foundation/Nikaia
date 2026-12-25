1. **What cost the most:** the waiting. There were two build cycles, and pre-push ran twice, each time with its expectations step over 977 tests. I needed the second cycle and the second pre-push only because `walk-version` went red. I could have known that before the first build. The helper's own slips (a probe written with backticks, `ref String`, `.to_string()`, returning a view) cost about four short probes.
2. **What I looked up:** that `prover_walk.nika` is now in `crates/nikaia-compiler/src/`, not `crates/nikaia-std/src/compiler/` as the issue says. I also looked up closure syntax (`fn(c) {…}`, not `|c|`), that `probe.nika --file` takes only paths below the checkout, and the `WALK_VERSION` x/y rule in `bounds_proven.nika`.
3. **Checks run:** the probes of the helper, two lower-std/build cycles, one bless run (9 tests), the fails-before run on `$NIKAIA_OLD`, `--both-settings` on the new test, and pre-push twice. The first pre-push was largely wasted: about 10 minutes of expectations before `walk-version` failed on a one-line fix.
4. **One change:** builder.md or the facts should say that any edit to `prover_*.nika` or `bounds_*.nika` needs a raise of `WALK_VERSION` in `bounds_proven.nika`, decided before the first build.
5. **What the issue lacked:**
   - `wrong I4`: the issue gives the path as `crates/nikaia-std/src/compiler/prover_walk.nika:3213`; the file is now `crates/nikaia-compiler/src/prover_walk.nika`, and the line is 9183.
   - `rules-gap`: the issue does not mention the second help, options/element (`dir.join(name)` with `Push into {first}`), which has the same collision when the list is called `dir`.
   - `knowledge: Core | a change to the walk's files turns pre-push's walk-version step red until WALK_VERSION is raised`.
6. Traps for the next builder:
   - `Fact: Core | Editing crates/nikaia-compiler/src/prover_*.nika (the walk's files) needs WALK_VERSION in bounds_proven.nika raised (x when a kept walk may hold what is not so, y when it only proves more or changes text built fresh), or pre-push's walk-version is red after a 10-minute expectations run.`
   - `Fact: Core | scripts/probe.nika --file takes only a path below the checkout; a scratch probe outside it runs with target/fast/nikaia run FILE from its own directory.`
   - `Fact: Core | A closure handed to String.split needs its parameter typed, fn(c: char), or rustc refuses the lowering with "type annotations needed" (2026-12-21, at 5d1906730).`
7. Work area:
   - `Fact: Ledger and bounds proofs | pre-push with a staged prover_walk.nika runs expectations (977 tests) and area-tests bounds_/prover_, about 10 minutes (2026-12-21, fa6d3e8f).`
