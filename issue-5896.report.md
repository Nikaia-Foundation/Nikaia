Result: done
Tests: `nikaia test --std --filter parser_runtime::` 37 passed, the 4 new `find` tests among them; `nikaia test --both-settings --project tests/compiler` with the prover, bounds, proved, ledger, ensures and bytes filters 463 passed, run before a last edit to a test helper in `find.nika`; the new compiler test fails on `$NIKAIA_OLD`, but that binary also lacks `bytes::first_of_two`, so the cleaner proof is the same code probed with the entry present and the fix absent, `at + 1  checked`, and `proved` after the fix; five of six deliberate breakages of `find.nika` were caught, the sixth does not change the result; ledgers (`ledgers.nika -- --check`) not run
Gate: green
Deviation: no searcher is kept per scan site, because a `ByteSet` cannot be a `comptime` and a kept one cost more (114.0 against 85.0 instructions at 40 bytes); two platform calls, `bytes::first_of_two` and `bytes::first_of_three`, not one; `fields` is written in both types, because a trait has no default bodies; the inline compare runs on every target, not only x86-64, and aarch64 is not measured; counted with a loop calling both versions directly, not with `find_profile.rs`, because no grammar can call the Nikaia one yet; a prover fix (`f(x) ?? return` reads the ledger's `ensures`) is in the first commit together with the two platform calls, not alone, because its test needs them
Found: `comptime S: simd::Fixed[u8, 16] = simd::splat(0x3b)` is refused: "error[NK1127]: `S` can't be computed while the program is built." "Its type has no form this compiler writes into the program that computes it."; so the out-of-line search rebuilds its repeated bytes per call, 54.0 against Rust's 52.0 instructions at 24 bytes for two bytes, 64.0 against 58.0 for three
Found: three bytes are also slower than Rust behind the first 32: 102.0 against 98.0 instructions at 40 bytes, 139.8 against 138.7 at 100; `fields` with two bytes 80.1 against 78.5 at 40; the cause is not checked
Found: `fn wrong() -> Vec[String] { return [] }` with `let a = wrong()` and `println(f"{a == []}")` passes the checker and stops in rustc: "error[NK1343]: Internal compiler error." "Rustc output: type annotations needed."; with `Vec[i64]` it prints `true`
Found: `let mut rest = hay[0..]` on a lent `hay: Bytes`, reassigned by `rest = rest[16..]`, copies the bytes without a word: it lowers to `let mut rest = nikaia_std::bytes::Bytes::from(...)`
Needs: none
Changelog: The compiler now proves more bounds after `f(x) ?? return`, where `f` is a function whose ledger entry promises something about its optional result.
Issue: wrong, I number not looked up: step 4 asks for counts with `examples/find_profile.rs`, which measures through a grammar, and no grammar can call the Nikaia module before the switch
Owner: none
Comment: #3931, a scan site can hold `FindBytes2` or `FindBytes3` as a `comptime`, so the generated code needs no `static`; Nikaia's three-byte search is slower than Rust's past the first 16 bytes until a `comptime` can hold a `simd::Fixed`
Friction: extra build cycles: `std.contracts` is compiled into the compiler, so the first `lower-std` refused the new entries, and `WALK_VERSION` was raised only after a full build
Pushed: local f50d046eb81ad22f44fc66eecd8fd6ea18223097
Commit: The parser runtime's search for two or three bytes in Nikaia (Fixes #5896)
Files: crates/nikaia-compiler/src/bounds_matched.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_matched.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/nikaia.unproved crates/nikaia-std/src/bytes.rs crates/nikaia-std/src/byteset.rs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia-std/std.contracts tests/compiler/tests/a_calls_optional_result_is_bounded_by_what_its_ledger_ensures.nika tests/compiler/tests/a_calls_optional_result_is_bounded_by_what_its_ledger_ensures.stdout packages/parser-generator/runtime/find.nika packages/parser-generator/runtime/lowered.rs packages/parser-generator/runtime/lowered/find.rs packages/parser-generator/runtime/nikaia.proofs

> The parser runtime's search for two or three bytes (#5896) is finished. It's in two local commits, neither pushed; the second carries `Fixes #5896`. `FindBytes`, `FindBytes2` and `FindBytes3` are now in `nikaia_std::parser_runtime`, and nothing calls them yet.
> 
> ## Checks
> - **Unit tests:** the 4 tests from `find.rs` pass under `nikaia test --std`, each against a plain byte loop. I broke the code in six ways. The tests caught five; the sixth only rereads a byte, so the result stays correct.
> - **Other checks:** the 463 prover, bounds and bytes tests pass, as do clippy and pre-push (1449 expectation tests). No package has more unproved checks than before.
> 
> ## Instructions per row, against Rust
> Counted with callgrind. I used a small loop that calls both versions directly, not `examples/find_profile.rs`, because no grammar can call the Nikaia one yet.
> 
> | `find`, field length | 2 bytes: Rust | 2 bytes: Nikaia | 3 bytes: Rust | 3 bytes: Nikaia |
> |---|---|---|---|---|
> | 9 (first 16) | 20.0 | 20.0 | 23.0 | 23.0 |
> | 24 (next 16) | 52.0 | **54.0** | 58.0 | **64.0** |
> | 40 (behind them) | 89.0 | 85.0 | 98.0 | **102.0** |
> | 100 | 123.3 | 117.3 | 138.7 | **139.8** |
> 
> `fields` with two bytes costs less at lengths 2 to 24 (15.0 against 18.4 at length 2) and slightly more at 40 (80.1 against 78.5). I didn't count `fields` with three bytes.
> 
> **Found, for the compiler:** a `comptime` can't hold a `simd::Fixed` (NK1127), so the out-of-line search rebuilds its repeated bytes on every call. That explains the slower 24-byte case, and probably the longer three-byte ones.
> ```nika
> comptime S: simd::Fixed[u8, 16] = simd::splat(0x3b)
> ```
> 
> ## Built differently from the issue
> - **No kept searcher:** a set holds only its bytes, so a scan site can keep it as a `comptime`. A `ByteSet` can't be a `comptime`, and keeping one cost more in the two-byte counts (114 at length 40).
> - **New Rust (for #557 / #125):** `bytes::first_of_two` and `bytes::first_of_three`, one memchr call each under ADR-platform-layer-v1, private to `std`.
> - **`fields` is written in both types**, because a Nikaia trait has no default bodies (by design).
> - **The 16-byte compare runs on every target**; Rust does it only on x86-64. I haven't measured aarch64.
> 
> ## Fixed on the way
> The prover used what `std` promises about an optional result for `x.f() ?? return`, but not for `f(x) ?? return`. It now does both. This is its own commit, with a test that fails on the old compiler. It raises `WALK_VERSION` to 98.4, and four index checks in the compiler are now proved.
> 
> ## Also broken, not touched
> - Comparing a list of texts with `[]` passes the checker but fails in rustc (NK1343); a `Vec[i64]` works:
>   ```nika
>   fn wrong() -> Vec[String] { return [] }
>   fn main() throws { let a = wrong()  println(f"{a == []}") }
>   ```
> - A reassigned cut of a lent `Bytes` silently copies the bytes (it lowers to `Bytes::from(…)`):
>   ```nika
>   fn tail(hay: Bytes) -> i64 sync {
>       let mut rest = hay[0..]
>       if rest.len() >= 16 { rest = rest[16..] }
>       return rest.len()
>   }
>   ```
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
