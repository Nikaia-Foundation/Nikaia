Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/sysroot_cache.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/sysroot_cache.nika crates/nikaia/src/sysroot.rs tests/compiler/tests/a_lent_tuple_part_that_copies_is_the_value.nika tests/compiler/tests/a_lent_tuple_part_that_copies_is_the_value.stdout tests/compiler/tests/sysroot_ledger_text_round_trip.nika tests/compiler/tests/sysroot_ledger_text_round_trip.stdout
Commit: lower-std's kept ledger text and phase times are written and read in Nikaia
Body: sysroot_cache.nika gains SysrootKeptLedger, sysroot_ledger_text/sysroot_ledger_read (same package-ledger-v2 bytes, with a read-back check) and SysrootPhases (from_env, lap, file, report, same lines); sysroot.rs loses ledger_to_cache, ledger_from_cache, KeptLedger and Phases. Two checker defects met on the way are fixed in check_core_stmt.nika: `for (n, k) in xs.iter()` (also `.take(n)`) and `let k = each.1` over a lent tuple bound a part that copies (i64, time::Duration) as a borrow, NK1343 when handed by value; now read out of the view.
Fixes: #4026
Tests: new a_lent_tuple_part_that_copies_is_the_value (both settings; failed NK1343 on the unfixed binary) and sysroot_ledger_text_round_trip (both settings) pass; `test --std --filter a_kept_ledger` ok; tests/compiler filters lent 195, tuple 109, for_ 110, walk 86 ok; cargo test -p nikaia --lib sysroot:: 8 ok; clippy, fmt, pre-push green; lower-std fixpoint unchanged; a new kept ledger entry is byte-identical (md5 19cc5b044040, 4779 B) to those the Rust wrote at 18:28 and 19:13 today; a salted rerun took the kept ledger (parse then graphs, no ledger lap); NIKAIA_LOWER_TIMES=1 prints parse, ledger, trust, graphs, names, files, assemble per book with the report lines as before
Gate: green
Deviation: one commit, not one per item: lowered.rs's LOWERED_DIGEST covers the whole lowered set, so commit.nika refuses a lowered file without it, and items 1, 2 and the checker fix share lowered.rs, sysroot_cache.nika and sysroot.rs; a warm cache from the old binary cannot be hit by the new one (entries are keyed by compiler_identity), so the oracle was checked as byte-identical entries plus a salted rerun of the new binary
Found: `use std::time` / `fn main() throws { let a = time::now(); let b = time::now(); let d: time::Duration = b - a; println(f"{d.in_nanos() >= 0}") }` (nikaia lower, HEAD b0adb248c) gives NK1103 "This value is `time::Instant`, but the `let` declares `time::Duration`"; std.contracts [type."time::Instant"] says "two instants give the span between (#2122)" with operators "- time::Instant", so it should type time::Duration; `a.since(b)` works; suspected: the checker types a library operator's result as its left operand's type and the operators entry has no result type (check_arith.nika, the binary-op result for library types; settle with scripts/where.nika on library_type_without's callers)
Needs: none
Changelog: Fixed | A part of a lent tuple that copies (`for (n, k) in xs.iter()`, `let k = each.1`) is its value, not a borrow; lower-std's kept ledger and phase times are Nikaia (sysroot_cache.nika)
Issue: fits I1-I13; its oracle "a warm cache from before the change lowers nothing again" cannot hold as written, since every cache key includes the compiler identity
Owner: none
Comment: none
Friction: `for (a, b, c) in self.files.iter().take(25)` needed a temporary `self.files.clone()` form to bootstrap the checker fix through one build, and a first, broader fix dereferenced zip/enumerate parts (E0614 in 6 lowered files), which cost two restore-and-build rounds
Disk freed: 0 (target/nikaia-project-tests 458M; / 49G free of 252G; no new cache entry over 100 MB)
Reviewed: d53267dfa877c79e6cc3a71d5a70fab9de3213076579694fab6d0ef7450d9be7
Pushed: local 5f0dcd1389fdb1d241c06078d308ba68523bf4d6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
Supervisor: 2026-12-19: auto-accepted (Result/Deviation as written)
