Result: done
Files: crates/nikaia-compiler/src/modules.nika crates/nikaia-compiler/src/project_members.nika crates/nikaia-compiler/src/project_tests.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/modules.rs crates/nikaia-compiler/src/lowered/project_members.rs crates/nikaia-compiler/src/lowered/project_tests.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/modules.rs crates/nikaia/src/project.rs crates/nikaia/src/sysroot.rs crates/nikaia/tests/it/dependency_ledger.rs tests/compiler/tests/a_dependency_lowered_into_a_crate_is_read_by_its_ledger.nika tests/compiler/tests/a_dependency_lowered_into_a_crate_is_read_by_its_ledger.stdout tests/compiler/tests/a_described_crate_contracts_names_heads_the_check_reads.nika tests/compiler/tests/a_described_crate_contracts_names_heads_the_check_reads.stdout
Commit: nikaia check reads a crate dependency by its ledger, as lower-std does (ADR-toolchain-package-reach-v1 D1-D3)
Body: A `crate = "…"` dependency (ProjectMembersDependency.lowered, from the manifest view) has no units in `modules_dependency_units` and no project member; `Program::of` absorbs its ledger, inferred as its own manifest says and cached under lower-std's `lowered-elsewhere-ledger-v1` key (`sysroot::lowered_elsewhere_ledger_at`), into library and contracts, and its name counts as a package; the Cargo build links the named crate (`project::lowered_crate`, the Cargo.toml at or above the package). Second, `project_members_foreign_of` reads a `[package] described` `crate.contracts` as lower-std does: its entries' heads are packages (`over_std_heads`) and its functions public to the package. Rust added (plumbing where the code is Rust, for #557/#125): project.rs `lowered_crate` and the manifest view field, modules.rs `Program.elsewhere`, sysroot.rs `lowered_elsewhere_ledger_at`.
Fixes: #4199
Pushed: local 48927881194f18968f824ee881bc14625c7ce914
Tests: new a_dependency_lowered_into_a_crate_is_read_by_its_ledger and a_described_crate_contracts_names_heads_the_check_reads pass --both-settings, both FAILED on b93e48b94b5d (`compiler/src/src doesn't exist`; NK1117 `words`); `nikaia check crates/nikaia/src/parsed.nika` and a `use compiler` probe there check in 0.6 s (before: src/src refusal); tests/compiler filters dependenc 31, described 6 ok; it dependency_ledger:: 8, foreign/described/own_rust 86 ok; project:: unit 10 ok; clippy, fmt clean; lower-std fixpoint holds
Gate: green
Deviation: the amendment's "sources beside the manifest" read the compiler's 286 files as units and refused them outside their own manifest (NK1245 arena, NK1186 std::node_id, NK1171 winnow_grammar, NK2202), so the check reads the ledger as lower-std does (ADR D2) instead
Found: none
Needs: none
Changelog: `nikaia check` of a package with a `crate = "…"` dependency reads that dependency's ledger as `lower-std` does and links its crate, and a `[package] described` `crate.contracts` gives its heads to the check (#4199)
Issue: ok; the amendment's sentence that the dependency's sources sit beside its manifest and are read was the wrong mechanism (ADR D2 says only its ledger is read); the crate.contracts heads gap was not named but blocked its Done-when
Friction: none
Disk freed: none (cache 1.9G, / 34G free, no new entry over 100 MB)
Reviewed: c147aba4f2365cb3844f2108797c0239b2bb8d20925ae7f040778e25a73559b9
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
