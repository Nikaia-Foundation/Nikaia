1. **Most cost:** finding a way to time the bounds proof per file. No switch exists, so I added temporary timing to the Rust adapter `crates/nikaia/src/bounds.rs`. I needed three builds to get it compiling (the crate's `String` is its own type, not `std::string::String`) and a fourth to put it back.
2. **Looked up:** the Rust entry point of the bounds proof (`nikaia::bounds::proven_traced`) and how the issue's run took its figures; that run's report is not in `docs/briefs/`. The brief could have named the commits under #2396 that claim the figure: one says "about 28 s to about 11 s" in its message.
3. **Checks:** `check --bounds` on the package (19 s) was half wasted, since it is not the build's path. Timing a rebuild after touching each file showed nothing, because any edit re-lowers the whole package. The timed cold build was the check that answered it. I ran no tests, since nothing changed.
4. **Change:** for a cost Found, the brief should first run `git log -400 --grep` on the file or function the Found names and read the measured figures in those commits' messages. That settles "fixed already" in one turn.
5. **What the issue lacked:**
   - `wrong I7`: there is no per-function limit on questions; the cost was rule checks walked again in every round.
   - `broke I5`: there is no command that reproduces the 28 s; it gives neither the binary nor the switch it was measured with.
   - `rules-gap`: no rule tells a performance issue how a fix is pinned without timing ("a test pins it" has nothing deterministic to compare).
   - `knowledge: Ledger and bounds proofs | A project build's bounds proof per file can only be timed by editing proven_traced in crates/nikaia/src/bounds.rs; NIKAIA_LOWER_TIMES covers only lower-std.`
6. Traps for the next builder:
   - Fact: Core | In `crates/nikaia` Rust, `String` is the crate's own type, not `std::string::String`, so a temporary debug map needs `std::string::String` keys and `.to_owned()` from `Text`.
   - Fact: Ledger and bounds proofs | Touching any one file of a package re-runs the whole package's lowering and bounds proof, so an incremental rebuild cannot isolate one file's cost.
7. For the next builder in the same work area:
   - Fact: Ledger and bounds proofs | Per-file cost: put env-gated `Instant` timing around `bounds_proven` and its `ask`/`ask_in` callbacks in `proven_traced` (`crates/nikaia/src/bounds.rs`), then cold-build a `git archive HEAD packages/logic` copy.
   - Fact: Ledger and bounds proofs | 2026-11-22, 2b0fe71f1: cold build of `packages/logic` takes 9.96 s wall (17.6 s user, 4 cores).
   - Fact: Ledger and bounds proofs | 2026-11-22, 2b0fe71f1: bounds_proven takes 0.98 s on sv_simplex (13,245 asks), 3.69 s on sv_sat (49,549 asks) and 2.00 s on sv_elim; every other file is under 1 s.
   - Fact: Ledger and bounds proofs | 2026-11-22, 2b0fe71f1: `check --bounds` over all of `packages/logic` takes 19 s wall (35.7 s user).
