1. **What cost the most.** Getting the lowered `keeps_without` to compile. `from context` gave NK1335 and NK1104. The plain form with a `remove` loop gave `'_` lifetimes and E0106. It took two build cycles before the iterator-filter form lowered cleanly. After that, the WALK_VERSION raise forced a lower-std cycle that re-proves std, for a change that touched only the signature.
2. **What I looked up.** Where keep inference lives (`keeps.nika`: KeepsBody and KeepsWalk). The NK1261 parameter and result branches (`types.nika` ~440-530). The site that refuses with NK1104 (`check_core_leaves.nika` 1595-1639). The pre-push walk-version rule. The brief could have named all four.
3. **Checks.** Useful: the bisect of the shadowing `let`, the known test run against HEAD's binary, the `--filter keep/shadow/lend` runs, the fixpoint check and pre-push. Wasted: the first build cycle with `-> KeepsBody from context`, and one with the `remove` loop. Both would have been settled by a 5-line probe on the old binary. The `cargo test --lib keeps::` run matched 0 tests.
4. **One change.** builder.md should say: a new function in a lowered `.nika` that returns a struct holding views gets its lowered signature checked first with a small probe (`nikaia lower` of a scratch file), before a full cycle.
5. **What the issue lacked.**
   - `rules-gap`: the issue joins two causes (a shadowing parameter in keeps, and NK1104 against NK1261 on a result). No rule asks an issue to split by cause.
   - `broke I7`: the cause was unmarked. No suspected file was named for either half.
   - `knowledge: Lowering | a prover_*/walk file changed only in a signature still needs a WALK_VERSION raise (y) and a lower-std that re-proves std (10+ min)`.
6. **Traps the next builder will meet.**
   - Fact: Lowering | A `-> Struct` built in a loop that calls `set.remove(name)` on a parameter's element lowers with `'_` lifetimes (E0106); building the sets with `iter().filter(...).cloned().collect()` lowers as `'r`.
   - Fact: Core | commit.nika refuses a report path outside the repository (`Outside`), so step reports go next to the brief in `docs/briefs/`.
   - Fact: Lowering | Fixing a keep inference can turn a lowered parameter from `Text` into `&str`, which breaks hand-written Rust callers in `crates/nikaia/src` (`project.rs:205`); run `cargo check` on `nikaia` after `lower-std`.
7. **For the next builder in this area (keep inference, no topic section named).**
   - Fact: Keeps and lends | Key files: `keeps.nika` (`keeps_block_from` and `keeps_without` narrow parameters per scope, #4394, 51d674b0), NK1261 in `types.nika` ~440-530, NK1104 for lent values in `check_core_leaves.nika` 1512-1639.
   - Fact: Keeps and lends | A quick check: `nikaia test --both-settings --project tests/compiler --filter keep` gave 273 passed, 0 failed on 2026-12-21 at 51d674b0.
