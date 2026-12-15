Result: done
Files: crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs
Commit: The bounds walk fills one shape list per walk, not one per question (#3332)
Body: `bounding_shape_key` now empties and refills two lists the walk owns (`BoundsWalk.asked_shape`, `asked_fresh`) instead of making `out` and `fresh` per question; `bounding_asked` looks the shape up by reference and stores `asked_shape.clone()` in `answers` only when it inserts it. A clone is allocated at the exact length, so the stored key grows no list. callgrind `--separate-callers3='*list::grown*'` on `check --bounds scripts/gate.nika`, base 0727156ad vs. this change: `grown<i64>` from `bounding_shape_key` 5,266 -> 60, all `grown<i64>` 35,879 -> 30,673, Ir 842,058,654 -> 840,771,694.
Fixes: #3332
Pushed: local 2a5016b05031a1782ab142b8409a401b61e87772
Tests: `check --bounds scripts/gate.nika` prints the same as the base binary (diffed); `nikaia test --both-settings --project tests/compiler --filter bound` 111 passed, `--filter prove` 181 passed; lower-std fixpoint holds (the second run left the lowered files unchanged); pre-push green. No new test: the output does not change, only allocations do.
Gate: green
Deviation: `out` is not made with `Vec(capacity: n)`, because its length is unknown until the terms are walked. It is a list the walk reuses, and `answers` gets a `clone()` of it at its exact length, which meets the goal of the item without a second walk to count the terms first.
Found: a struct that declares one field twice passes `check` and fails in rustc: `struct P {\n\ta: i64,\n\ta: String,\n}\n\nfn main() throws {\n\tlet p = P { a: 1 }\n\tprintln(f"{p.a}")\n}`: `nikaia check` prints `Checked ...` (exit 0) and `nikaia run` prints `error[NK1343]: Internal compiler error.` with `Rustc output: field `a` is already declared.` It should be refused by the checker, as NK1343's own help says ("the checker accepted it, and Rust refused the code it became"). Only the literal's NK1172 (`check_buildtime.nika` `a_field_written_twice`) exists; no check covers the declaration. Suspected: the struct declaration pass in `check_fields.nika` (check: grep it for a per-struct name set). A new NK code is needed: no decision yet.
Needs: none
Changelog: The bounds walk reuses one list per walk for the shape of a question: `check --bounds scripts/gate.nika` grows 5.2k fewer lists (35.9k to 30.7k).
Issue: complete
Friction: my first field name `shape` was already a `BoundsWalk` field (`BodyShape`). `check` accepted the second declaration and only the struct literal drew NK1172, which cost one lower-std cycle.
Disk freed: none (project-tests cache 2.7G, disk 8.2G free; no new cache entry over 100 MB)
Reviewed: b6b2c93cc0f3390a9c17ec44d33859ec9b3a2ae687d054fb77ec78e2eb136a02
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
