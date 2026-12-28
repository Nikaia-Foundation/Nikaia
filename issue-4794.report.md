Result: partial, steps 1 and 2 are committed (`ea428b0e`, not pushed); step 3 is left: the parser half is written and tested as a patch but not merged, the Nikaia half is not started, and a valid `depth:` is refused with `NK1411` until then
Tests: the 3 new tests fail on the old compiler and pass on the new one with `--both-settings`; 7 neighbour tests pass; winnow-grammar with the patch: 744 passed, 1 failed (`ui`, on `state.rs` and `emit.rs`, which fail with the same output on the untouched `7529c64`), `depth_test` 8 of 8 also with `trace` and with `rayon`; callgrind of a nested-list grammar called without a limit: 152,308,646 instructions with `#[depth]` and without it; a Nikaia call without `depth:` was not measured
Gate: green for `scripts/pre-push.nika` (exit 0); I have no record of `cargo clippy --all-targets -- -D warnings` on the Nikaia checkout, where only lowered Rust changed, so run it; in winnow-grammar clippy, fmt and doc are green, `cargo test --workspace` and `scripts/test-edges.sh` are red on the `ui` test above
Deviation: steps 1 and 2 are one commit, because `lowered.rs` holds one digest over both
Deviation: a valid `depth:` is refused with `NK1411` and has a test for it, which the issue does not ask for, because a limit dropped in silence would be none
Deviation: no pull request is open for winnow-grammar, because this run may not push; the patch and its text are `winnow-grammar-depth.patch` and `winnow-grammar-depth.pr.md` in `docs/briefs/recursion-depth/`, which git ignores
Deviation: a rule that was only tried and did not match is not counted as a level, because counting it made the result depend on the `Diagnose` mode
Found: winnow-grammar's `tests/ui/state.stderr` and `tests/ui/emit.stderr` do not fit rustc 1.101 on the untouched `7529c64`: `tests/ui/state.rs [should fail to compile] ... mismatch`, `tests/ui/emit.rs [should fail to compile] ... mismatch`
Found: the driver's check of `05a6e10e0b` did not finish and needs another run, most likely because my parser builds filled the shared disk: `incomplete 05a6e10e0b2ba8a087f16be4407ade60db5c55fb stopped: less than 3 GB of disk left`
Needs: none
Changelog: A constant `depth:` below 1 at a grammar call is refused, a rule can no longer declare an option named `depth`, and a valid `depth:` is reported as not supported yet.
Issue: the work order names the winnow-grammar pin as `f148143`, but both `Cargo.toml` files pin `7529c64`; step 3 needs a merge by the owner in the middle, so the issue cannot be finished in one run; I cannot match these to I-numbers, as I did not check them against `docs/issues.md`
Owner: none
Comment: #5359, the patch adds a level count that runs only in the `_depth` entries, chosen by the error type; a parse without `depth:` counts nothing, so throwing before the stack is full needs its own mechanism
Friction: winnow-grammar builds with full debug info filled the disk and had to be repeated, and the first pre-push run was started in the foreground, moved to the background and lost to its 10-minute limit
Pushed: local ea428b0e754e54cb871bc880f83385b0dd9ddb69
Supervisor: 2026-12-28: accepted, steps 1 and 2 are done; the parser half of step 3 is winnow-grammar pull request 104, which the owner merges; the Nikaia half follows after it
Commit: An entry's `depth:` is checked, and its name is the compiler's (#4794)
