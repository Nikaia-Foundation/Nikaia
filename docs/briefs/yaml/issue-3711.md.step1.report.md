Result: partial
Files: crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/ledger.nika crates/nikaia-std/src/compiler/ledger_text.nika crates/nikaia-std/src/compiler/panics.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ty.rs crates/nikaia-std/src/compiler/lowered/ledger.rs crates/nikaia-std/src/compiler/lowered/ledger_text.rs crates/nikaia-std/src/compiler/lowered/panics.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/nikaia.contracts tests/compiler/tests/runtime_parts_a_program_reaches.nika tests/compiler/tests/runtime_parts_a_program_reaches.stdout
Commit: The ledger's reaches: the runtime parts a function can reach, over the whole program (ADR-threads-v3 D9)
Body: First item of #3711: a new ledger column `reaches` ("tasks", "timers", "readiness"), inferred in panics.nika beside `places`, callees first. Sites: an `async` task or `spawn` (body not walked: every part), an async group and a `select` (every part), `par_iter`/`par_fold` (tasks), a library callee's `reaches` (a grammar entry with `pieces`: tasks), and every part for a call nobody can see into or a library function no ledger describes (fail closed). std.contracts marks the Rust entries by hand: task::ChildHandle doors, supervisor, rt::pool::Pool::start (tasks), sleeps and deadlines (timers), net (readiness). Part III 13.5 gains the row. Measured: the yaml load bench program and a file reader reach no part; the runtime and the entry do not read the column yet. A call through a trait method (its entry is the declaration) reaches every part; `text::decoded` therefore does (it calls `text::Decode`). The drift test it::contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources passes.
Part: #3711
Tests: it contracts:: green (std.contracts agrees with its Nikaia sources); pre-push green (expectations 834); new tests/compiler/tests/runtime_parts_a_program_reaches.nika passes on target/fast/nikaia and FAILED on $NIKAIA_OLD (no reaches lines); ledger tests task_with_a_proved_index_adds_no_failure, a_dependency_whose_shipped_ledger_lies_runs_nothing_at_build_time, an_uncalled_pub_own_entry_is_refused, yaml_and_lowering_from_no_book_give_the_committed_contracts, a_task_whose_index_a_private_summary_proves_needs_no_throws ok (--both-settings); lower-std fixpoint clean
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: The ledger records the runtime parts a function reaches - `reaches = ["tasks", "timers", "readiness"]`, inferred over the call graph and across packages, every part where a call cannot be seen into (ADR-threads-v3 D9).
Issue: complete
Friction: none
Reviewed: 4c8ecd086454cb692ad825a879649b85e8419d5dd799cae3af32fbcdab7cd8e0
Pushed: local 0f81e4c8edba4a187c06287023e135fb0d37b7ca
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
