1. **Most time:** the build cycle (old `lower-std`, build, new `lower-std`), about 10 minutes of waiting. Tracing the cause took 5 turns.
2. **Looked up:** where the `for` element is typed (`elements_walked` / `element_walked` in `check_types.nika`, called from `check_core_stmt.nika`), and `stamped_if` in `check_core_places.nika`. I also read ADR-281 D22–D25. The issue named the right two suspects, so this was cheap.
3. **Checks:** the probe on HEAD and after the build, three shape probes, and the new test on the new binary and on `$NIKAIA_OLD`. Also the tests/compiler filters (seen, lock, for_, stamp, shared, access, update), `it::examples`, the `hello-http` check, the fixpoint build, clippy on `nikaia-std` and pre-push. The `access`/`update`/`shared` filters were mostly redundant after `seen`/`lock`. The fixpoint build was a no-op, as expected for a checker-only change.
4. **One change:** builder.md could say that a checker-only change (no lowering rule touched) needs no fixpoint build when the second `lower-std` only rewrote the changed files' own lowered output. That saves one call.
5. **The issue:** `complete`. Its probe reproduced as written, and the suspected function was right.
   - knowledge: Core | A type wrapper the checker adds (`Seen[T]`) is lost wherever a shape match (`element_walked`, `parts_walked`) matches on the name without unwrapping it first.
6. **Traps:**
   - Fact: Lowering and lower-std | A checker-only `.nika` change rewrites just its own `lowered/*.rs` and `lowered.rs`, and the fixpoint `cargo build` after it is a no-op.
   - Fact: Probes | A checker defect about `Seen` stamps shows only when the value reaches a lock door (`n.set(x)`); a `println` of the same value proves nothing.
7. **Next builder in this area:**
   - Fact: Locks and stamps (new) | Stamp rules live in `check_doors.nika` (`a_set_that_reads_what_it_writes`, NK2205), `check_core_places.nika` (`stamped_if`, field reads) and `check_types.nika` (`elements_walked` for `for` bindings, fixed 2026-11-22 in 3cb5cde2).
   - Fact: Locks and stamps (new) | `element_walked` is also called from `check_core_call_on.nika:928` and `check_core_method.nika:1106` without unwrapping `Seen`; whether a lambda's element over `order.get()` (for example `.iter().map`) drops the stamp is unprobed as of 2026-11-22.
