Result: done
Files: crates/nikaia-std/src/compiler/check_arith.nika crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/check_core_stmt.nika crates/nikaia-std/src/compiler/check_items.nika crates/nikaia-std/src/compiler/ledger.nika crates/nikaia-std/src/compiler/ledger_text.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_arith.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered/check_core_stmt.rs crates/nikaia-std/src/compiler/lowered/check_items.rs crates/nikaia-std/src/compiler/lowered/ledger.rs crates/nikaia-std/src/compiler/lowered/ledger_text.rs crates/nikaia-std/src/compiler/lowered/ty.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/std.contracts docs/specification/30-nikaia-tooling.md tests/compiler/tests/std_types_take_only_their_arithmetic.nika tests/compiler/tests/std_types_take_only_their_arithmetic.stderr tests/compiler/tests/std_types_keep_their_arithmetic.nika tests/compiler/tests/std_types_keep_their_arithmetic.stdout
Commit: Refuse arithmetic a std type's ledger does not list (NK1191)
Body: A ledger key `operators` (Part III 13.5) lists each library type's arithmetic ("+ time::Duration", "* u32", "u32 *", bare "+", "neg", "not"); `arith_library_refused` (check_arith.nika) and `library_type_without` (check_items.nika) refuse the rest with NK1191 in binary, compound and unary operators, as for an own struct. Listed: time::Duration, time::Instant, Wide, simd::Lanes/Fixed/Mask (ADR-377's lane check still decides); thread::Id, time::Real and bigint::BigInt list none. An unknown side is left to the other checks, and what the left type's ledger takes stands.
Fixes: #2122
Pushed: local 7eda3f7c0f71998871a0fc06b82b8d60707550bc
Tests: new std_types_take_only_their_arithmetic (stderr, 5 NK1191) failed on the unfixed compiler (NK1343 x5) and passes --both-settings; std_types_keep_their_arithmetic passes on both; filters simd 13, wide 27, time 62, duration 6, arithmetic 5, thread 6, operator 4 all ok; probe matrix of 19 shapes as expected; clippy, pre-push and expectations (803) green; lower-std fixpoint clean
Gate: green
Deviation: none
Found: `use std::time` / `fn main() throws { let a = time::now(); let b = a + 2.seconds(); let c = b - a; let x: bool = b; let y: bool = c; println("x") }` gives only NK1103 for `x` (1 type error) with target/fast/nikaia at the fix; it should give NK1103 for `y` too, because `Instant - Instant` is a `time::Duration` (Rust's `Sub<Instant> for Instant`, std.contracts operators "- time::Instant"); `c` is typed unknown, suspected in check_core_ops.nika check_core_ops_outcome's result typing for a library operator (check: a trace of the Ty given to `c`)
Needs: none
Changelog: Arithmetic on a std type is checked: the ledger's new `operators` key lists what each type has (a span adds, takes and scales by a `u32`; an instant moves by a span), and `time::now() + 1` or `thread::id() + 1` is refused with NK1191 instead of failing in rustc as NK1343.
Issue: good
Owner: none
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 5.4G free of 252G (87%), no new cache entry over 100 MB
Reviewed: 6b54af3910cc276a05834127c9d6cce3f7fd26eda88f45d937a57af95c50f846
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
