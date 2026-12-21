Result: done
Files: crates/nikaia-compiler/src/check_access.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_access.rs crates/nikaia-std/src/foreign.rs crates/nikaia-std/src/io.rs crates/nikaia-std/src/supervision.rs crates/nikaia-std/src/tasks.rs crates/nikaia-std/std.contracts tests/compiler/tests/a_program_builds_a_std_crashed_record.nika tests/compiler/tests/a_program_builds_a_std_crashed_record.stdout tests/compiler/tests/a_std_records_private_field_is_refused.nika tests/compiler/tests/a_std_records_private_field_is_refused.stderr
Commit: A program builds a std record: task::Crashed, supervisor::Escalated and io::BadText hold block::Text, Crashed's runtime fields are private with defaults
Body: The std records' String fields are crate::block::Text in Rust (a program's text lowers to Text), so `task::Crashed { message: "a", site: "b" }` and `supervisor::Escalated { message: "a" }` build. Crashed's over_budget, cancelled, abandoned are declared in std.contracts as private fields with defaults (ADR-331 D5), so the emitter fills them; in Rust they are #[doc(hidden)] pub so the literal compiles. check_access field_is_reachable now refuses a std module's private field with NK1110 (it drew NK1107 or NK1343) and lets std's own files reach it. Rust added (#557/#125): field retypes and .into() at the construction sites in tasks.rs, supervision.rs, io.rs, foreign.rs; no new function.
Fixes: #3417
Tests: new a_program_builds_a_std_crashed_record (failed on the unfixed compiler, NK1343) and a_std_records_private_field_is_refused (failed unfixed, NK1107) pass --both-settings; 23 existing tests on Crashed, NotText and supervisor pass one by one; std_private_function_is_refused passes; clippy -D warnings clean, cargo fmt, pre-push green (expectations 868); lower-std fixpoint unchanged
Gate: green
Deviation: the issue's second probe `io::IoError::NotText(io::BadText{...})` still draws NK1343 for the Box (its `what` String mismatch is fixed); filed as Found, the Done when (Crashed probe builds and prints) holds
Found: a std enum variant whose Rust payload is boxed cannot be built by a program, no decision yet: `use std::io` / `fn main() throws { let e = io::IoError::NotText(io::BadText { what: "mine", bytes: Bytes([1, 2]), offset: 3, line: null }); println(e.message()) }` draws NK1343 "Expected struct `Box<BadText>`" on HEAD's build, should build (std.contracts declares the variant `NotText(io::BadText)`, a legal call); suspected: the emitter boxes a variant payload only for the program's own types (facts.boxed_members filled in check_items.nika, emit_call_boxed_variant in emit_core_calls.nika) and std.contracts has no key saying a std variant is boxed; the choice is unbox in Rust or add a contract key
Found: a program literal of `supervisor::Handed` draws NK1343, no decision yet: `use std::supervisor` / `fn main() throws { let e = supervisor::Handed { message: "a" }; println(e.message) }` gives two NK1343 (rustc mismatched types String vs block::Text, and missing private fields exit, code, itself) on HEAD's build; std.contracts declares `fields = ["pub message: String"]`, so the literal is legal by Part I 9.2; traced: crates/nikaia-std/src/supervision.rs struct Handed holds `itself: Option<Box<dyn Error + Send>>` and `code: i32`, which no contract field default can name; needs a decision whether a program may build a Handed (else the contract should refuse its literal)
Needs: none
Changelog: Std records a program builds: `task::Crashed { message, site }` and `supervisor::Escalated { message }` build from a program's text, and a std record's private field is refused with NK1110.
Issue: the issue merged two defects in one Found line (the Text mismatch and the boxed variant payload); the boxed one needs its own decision
Owner: none
Comment: none
Friction: `nikaia test --bless --filter a_std_records_private_field_is_refused` in tests/compiler wrote no .stderr; I wrote it from the test's output by hand
Disk freed: target/p3417 removed; target/nikaia-project-tests 1.8G kept, / 6.0G free of 252G (85 % used), no new cache entry over 100 MB
Reviewed: 4ef47e84cde61a77e11fc96ebcd8213cc1845704db3c299dc4fd6cca340125e6
Pushed: local 529f60802cfdefc87bff6de0cf79c656d41d408f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-15: auto-accepted (Result/Deviation as written)
