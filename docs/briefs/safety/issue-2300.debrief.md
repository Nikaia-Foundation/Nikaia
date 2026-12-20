1. **What cost the most:** wiring `fs::Root::join` and `fs::Root::path`. A method on a Rust enum cannot be declared from `.nika`, so I needed the emitter mapping in `emit_call_span_function`. On top of that came three small refusals, each costing a build or probe: `requires` syntax (does not exist), NK1102 on the contract `(p: String)`, and rustc's "cannot find `path`" until the prelude re-export. The cold rebuild of a stale binary at the start cost about 4 minutes.
2. **What I had to look up:**
   - The runtime-module pattern: `runtime/*.nika`, then `lib.rs` re-export, prelude line and a hand-written `std.contracts` entry.
   - `time_spans` as the precedent for mapping a method to a function.
   - That `prover_std_properties` already registers pure, sync `bool` functions.
   - That a precondition is a leading `assert` (Part III 14.2).
   - That `EXPECTED.txt` is regenerated with `--example specification`.
3. **Checks run:** the 5 new tests plus the 2 touched ones; fails-before on the old binary; `it specification:: contracts:: shipped_ledger::`; `nikaia-std --lib`; clippy; fmt; pre-push. Clippy was not wasted: it caught two lints in the lowered runtime file. The full `nikaia-std --lib` run was marginal.
4. **One change:** a builder-facts line: "a new `std` module = `runtime/X.nika` + `lib.rs` `pub mod` re-export + prelude `pub use` + `std.contracts` with `ref String`".
5. **What the issue lacked:**
   - `wrong I7`: step 2 ("register both in the prover"). `prover_std_properties` already reads the ledger.
   - `wrong I5`: it named `a_file_or_stdin_read_is_untrusted_unless_marked` for change, but that test uses `read_to_string(trusted:)`, which D16.1 keeps.
   - `rules-gap`: it named `src/path.nika` as a location that has no build step.
   - `knowledge: Lowering | a method on a std Rust enum is emitted as a runtime function via emit_call_span_function.`
6. **Traps for the next builder:**
   - Fact: Core | A new `std::X` module needs `pub use crate::X;` in the `nikaia_std` prelude in `lib.rs`, or the lowered program fails with rustc "cannot find module `X`".
   - Fact: Lowering | In `std.contracts`, a borrowed text parameter is written `ref String`; a bare `String` means owned text and draws NK1102 at the call.
   - Fact: Lowering | The `runtime` module in `lib.rs` has its own clippy allow list, separate from `tools`; a lowered runtime file can need lints added there, such as `explicit_counter_loop` and `manual_range_contains`.
