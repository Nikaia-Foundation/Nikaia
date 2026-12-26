1. **Most turns:** I tested the `whole` probe last instead of first. Before that I spent turns on the std side: writing the contracts, `io.rs` and `stdout.nika`, plus a cold rebuild because the contracts are compiled into the binary. Only then did the user-call probe w1 show the emitter defect. Restoring the tree afterwards cost one more full `lower-std` and build cycle.
2. **Looked up myself:** that `throws = "throws(f)"` is only built for sequence steps (`check_core_call_on_failed_through` kinds 1-4, `emit_core_calls.nika`); that `ledger.nika` can't combine `throws(body)` with named errors; how a rethrow in a handler gets its type (`emit_core_throw`, `caught_boxed`); and the doors of the races walk (`check_walks.nika`, `order.nika`).
3. **Checks:** the probes p1-p5 and w1 were all useful. Wasted: the first `lower-std` on the old binary (NK1171 until I rebuilt it), the busy-wait loop I started and killed, and the restore cycle, which a probe-first order would have avoided.
4. **Change that would save the most:** have builder.md say that a probe needing a contract runs on a binary built with that contract, and that the user call is probed before any std code is written.
5. **What the issue lacked:**
   - `broke I7`: step 1's probe only checked that the form parses. It never checked that a std method with a `throws(body)` contract lowers, so the blocker hid behind "parses".
   - `rules-gap`: the issue didn't say that no std function has a box error channel, nor how a callback's failure plus `IoError` would be declared.
   - `knowledge: Lowering | a std fn's failure set is inferred from its own body, since no callers are known, so a rethrow of a `fn() throws` parameter's error is reopened as that set`.
6. Traps the next builder will meet:
   - Fact: Core | `std.contracts` is compiled into the binary, so a new contract needs `cargo build` before `lower-std` sees it.
   - Fact: Lowering | a `throws(f)` contract on a method that is not a sequence step is emitted as a list `map` (`.into_iter()…collect`), kind 4 in `check_core_call_on_failed_through`.
   - Fact: Lowering | `throw error` of a callback's failure in a function with more than one error type fails rustc (NK1343) or panics at run time ("asked holds first").
7. Fact: none (no topic section named, nothing measured).
