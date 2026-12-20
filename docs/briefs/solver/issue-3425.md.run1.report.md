Result: blocked
Files: none
Commit: none
Body: Probe of #2788 run on develop 2bb9b4c01 (target/fast/nikaia newer than every crates/ commit): `struct Ring { slots: Vec[i64], assert(slots.len() == 4; message: "four slots") }`, `impl Ring { fn swap_last(mut self, n: i64) throws { let x = self.slots.pop() ?? 0; let y = fail(n); self.slots.push(x + y) } fn last(ref self) -> i64 { return self.slots[3] } }`, `fail` throwing `Bad::Big` above 10: `nikaia run` gives NK1300 "`self` is not a whole number the prover reads" at swap_last's rule assert, and `check --bounds` gives `31 self.slots[3] checked: a fixed index into a list no fact gives a length`. Unchanged, so decision (b) is still needed. Traced by reading, nothing edited: the units are the Rust `Parsed` (crates/nikaia/src/parser/mod.rs:320), owned by Rust callers (sysroot.rs:307/486/696/883, migrate.rs:196/210/232, comptime_run.rs:210/577, grammar_run.rs:354, emit via modules.rs). These callers pass `&[&Parsed]` to infer_package_with (contracts/mod.rs:775), which hands ledger_infer_package only `ref Vec[ParsedView]`. The emitter then lowers those same Rust `Parsed` values. So the step has no place where "the units are Nikaia values". A pass inside ledger_infer_package cannot change what the emitter lowers. A re-check goes through the Rust adapter check::check_for_the_ledger, and its Checked goes into InferHost.checked (Rust).
Pushed: none
Tests: none run (nothing changed); the probe above on target/fast/nikaia
Gate: green
Deviation: none
Found: the 2026-12-07 decision on #3425 (insert the ADR-369 rule asserts after throws inference "where the units are Nikaia values", no Rust added) cannot be built, no decision yet: no such place exists. Every unit is a Rust `Parsed` (parser/mod.rs:320, with Mutex next_id, PathBuf, interner), owned by about ten Rust callers of infer_package*/infer_checked (sysroot.rs x4, migrate.rs x3, comptime_run.rs x2, grammar_run.rs). Nikaia sees each unit only as a read-only `ref Vec[ParsedView]` in ledger_infer_package (ledger_items.nika:994). The emitter lowers the caller's `Parsed`, so asserts inserted on a Nikaia copy never reach the lowered program. Building it needs either `Parsed` and the callers' unit ownership moved into Nikaia first (an epic for #125), or Rust plumbing (`&mut` units through infer_package_with, or a host method that rewrites the items). The decision ruled out the Rust plumbing.
Answered-Needs: supervisor decision on #3425: either allow the Rust plumbing for decision (b) of #2788 (mutable units through infer_package_with plus a re-check of the changed units in InferHost), or file and order first the move of `Parsed` and its callers' ownership into Nikaia, which this step would then wait for
Changelog: none
Issue: wrong I7: the decision assumes a place where the units are Nikaia values; the inference pass gets only `ref Vec[ParsedView]` of Rust-owned `Parsed`, and the emitter lowers those `Parsed`; broke I9: To build is still the generic bug template, not the steps of decision (b); broke I11: names no files (contracts/mod.rs infer_package_with and InferHost, parser/mod.rs Parsed, ledger_items.nika ledger_infer_package, type_rules.nika tr_fails_changed)
Comment: #2788 decision (b) is blocked a second time (#3425): the 2026-12-07 ruling ("run where the units are Nikaia values, no Rust added") has no place to run, because every unit is a Rust `Parsed` owned by Rust callers, and the emitter lowers those values
Friction: none
Disk freed: none (target/nikaia-project-tests 720M, / 12G free, no new entries over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Answered-Needs: #2788, #125, #3574

Supervisor: handled 2026-12-12. The owner decided #3574 as variant (a): no Rust plumbing, porting Parsed not pulled forward; #3425 rewritten to variant (a) and ready.
Needs: none
