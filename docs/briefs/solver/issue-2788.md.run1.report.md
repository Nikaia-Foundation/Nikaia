Result: blocked
Files: none
Commit: none
Body: Probe run on develop (4f2797b61, target/fast/nikaia current): `struct Ring { slots: Vec[i64], assert(slots.len() == 4; message: "four slots") }` with `fn swap_last(mut self, n: i64) throws { let x = self.slots.pop() ?? 0; let y = fail(n); self.slots.push(x + y) }` and `fn last(ref self) -> i64 { return self.slots[3] }`: `nikaia run` gives NK1300 on swap_last's closing brace (`self` is not a whole number the prover reads), and `check --bounds` gives `24 self.slots[3] checked: a fixed index into a list no fact gives a length`. Still by design (tr_fails_changed in type_rules.nika) until decision (b) is built. Ruled out a panics-column conflict: panics.nika panics_call counts an accepted `assert` as proved or a precondition, so asserts inserted after infer_throws leave `panics` right.
Pushed: none
Tests: none run (nothing changed); the probe above on target/fast/nikaia, which no compiler commit postdates
Gate: green
Deviation: none
Found: decision (b) of #2788 (put the ADR-369 rule asserts in after throws inference) cannot be built without new Rust, no decision yet: (1) `ledger_infer_package` (ledger_items.nika) calls `host.infer_throws`, but the units it runs over are `&[&Parsed]`, held read-only by the Rust LedgerInferHost impl in crates/nikaia/src/contracts/mod.rs (`self.units`). The program can be changed only at the about eight Rust callers of `infer_package_checked` / `infer_package` / `infer_checked` (modules.rs `of`, sysroot.rs x3, comptime_run.rs x2, grammar_run.rs, migrate.rs x3, specbook.rs, emit/mod.rs:652), or by a new host method plus a RefCell over the units. (2) Re-checking only the inserted asserts has no entry point: the checker checks whole units (`check_program`), and the per-unit `Checked.facts` (CheckFacts, 123 maps keyed by node id in check_facts.nika, no merge function) live in the host's Rust `checked: RefCell<Vec<Checked>>`. Traced by reading those files; nothing was edited.
Needs: supervisor decision on #2788 (b): whether the Rust plumbing for the new step is allowed (a host method or the callers of infer_package_checked), and how the inserted asserts get their checker facts: check a made-up method `fn __rule(ref self) { assert(..) }` on its own and merge its CheckFacts into the unit's, or check again only the units that got asserts
Changelog: none
Issue: broke I9: the To build list is the generic bug template (reproduce, fix, test), not decision (b)'s steps; broke I11: no files named, though the step touches the pipeline (ledger_items.nika, the Rust ledger host, check facts, type_rules.nika tr_fails_changed and across_files)
Comment: #2518 #2788's decision (b) is waiting on a second supervisor decision: building it needs Rust plumbing (the ledger host's units are read-only `&[&Parsed]`) and a way to check the inserted asserts alone (no checker entry checks one statement; CheckFacts has 123 id-keyed maps and no merge)
Friction: none
Disk freed: none (target/nikaia-project-tests 1.9G, / 37G free, no new entries over 100 MB)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Needs: #3425
