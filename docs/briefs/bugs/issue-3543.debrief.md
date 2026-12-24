1. **Most turns:** finding the cause. The issue pointed at `bounding_while`/`bounding_assume`, but the real cause was in `bounds_around`: it knows frames only for the current file's own methods. Showing that took a trace and several two-file variants on a HEAD copy. My first fix, a bare-name set, then lost 35 proofs in `sv_simplex`, because another file's `push` collided with std `push`. That cost a full extra cycle.
2. **Looked up:** how a call gets its frame (`called_frame` → `std_receivers` → `Type::method`), the fallback through `keeps_length`, and that `BoundsBeside` is the only thing other files tell the walk. I also had to learn the `WALK_VERSION` rule from pre-push.
3. **Checks run:** the bounds trace, HEAD-copy variants, two-file probes, cycles to a fixpoint, the new test with the old and new binaries, `cargo fmt`, and pre-push twice. Wasted: the first pre-push, which went red on `walk-version` and forced an extra re-lowering cycle, plus one fixpoint cycle that only confirmed the `nikaia.proofs` hash.
4. **One change:** builder.md should say that any change to a bounds file raises `WALK_VERSION` in `bounds_proven.nika`, x for a soundness fix and y for more proofs, before the first cycle.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `bounding_while`/`bounding_assume` was false. The cause was that `bounds_around` builds frames from one file only.
   - `broke I7`: the suspected cause came with no settling check, such as the `--bounds-trace` command.
6. **Traps:**
   - Fact: Ledger and bounds proofs | A change to a walk file (`bounds_*.nika`) needs a `WALK_VERSION` raise in `bounds_proven.nika`, or pre-push goes red on `walk-version` after a full cycle.
   - Fact: Ledger and bounds proofs | Method names in `Around.changing_receivers` are bare names, not tied to a type, so adding package-wide names disables std tracking such as `push`; give per-type `Type::method` frames instead.
   - Fact: Core | `nikaia test --filter` runs the compiler's own `test` blocks, not one `tests/compiler` program; record a new program's `.stdout` by running it with `nikaia run` from a scratch copy.
7. **Work area:**
   - Fact: Ledger and bounds proofs | `nikaia lower-std --bounds --bounds-trace FILE.nika:LINE` prints the open goal and its facts, and is the settling check for a lost guard (2026-12-19, HEAD 4aa6d01b1).
   - Fact: Ledger and bounds proofs | A two-file package probed with `nikaia check --bounds src/main.nika` reproduces the cross-file frame cases in seconds (2026-12-19, commit 3a8175ffd).
