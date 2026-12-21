Result: partial
Files: crates/nikaia-std/src/io.rs
Commit: Kani mode: stdout's write primitive at Fd::write under cfg(kani), Ok or a simple io::Error (ADR-proof-kani-v1 D4 amendment 8, ADR-platform-layer-v1)
Body: Platform primitive (ADR-platform-layer-v1), Rust for #557/#125. Fd::write is split: #[cfg(not(kani))] keeps today's body (the normal build is unchanged, D1); the #[cfg(kani)] arm takes the descriptor (self.file()?), returns Ok(()) for nothing to write, else kani::any() between Ok(()) and Err(ErrorKind::Other.into()). KaniOut's std::io::Write impl and its written() helper (amendment 7's write_vectored arm) are removed; KaniOut stays as the descriptor. Items 1-2 built; item 3 run; item 4 holds: the simple error's drop still runs CBMC out of memory, reported as a D8 finding below, arm not narrowed.
Part: #4521
Pushed: local 2f08eb48f05c5a6fdbfe8558f380f28a181166e8
Tests: probe `fn shown(n: i64) throws { assert(n >= 0 && n < 1000); println(f"{n + 1}") }` + `fn main() throws { shown(4) }` as tests/shown.nika (stdout `5`) in a scratch package, `nikaia test --kani --project .` under ulimit -v 7812500: harness __nikaia_kani_shown CBMC `Out of memory`, status 6, 196 s; settling check with the arm cut to `Ok(())` only (not committed): test ok, verified, 284 s, no io::error unwinds; cargo check and clippy -D warnings of nikaia-std, cargo fmt --all --check, pre-push green
Gate: green
Deviation: none
Found: Kani mode (ADR-proof-kani-v1 D8): the drop of a simple `std::io::Error` (`ErrorKind::Other.into()`) still runs CBMC out of memory under the 8 GB cap; probe `fn shown(n: i64) throws { assert(n >= 0 && n < 1000); println(f"{n + 1}") }` + `fn main() throws { shown(4) }` as a test program, `nikaia test --kani --project .` with Fd::write's cfg(kani) arm `if kani::any() { Ok(()) } else { Err(std::io::ErrorKind::Other.into()) }`: `Out of memory`, `CBMC failed with status 6`, 196 s, after `Unwinding recursion <core::io::error::CustomOwner as Drop>::drop iteration 17`, `drop_glue::<core::io::error::Custom>` iteration 3 and `Not unwinding recursion std::ptr::drop_glue::<std::io::Error> iteration 18`; should give VERIFICATION SUCCESSFUL (#4521 Done when); traced: with the arm cut to `Ok(())` the same probe verifies in 284 s, so the cost is io::Error's bit-packed Repr drop, whose Custom branch CBMC keeps for a symbolic repr (core/src/io/error/repr_bitpacked.rs decode_repr); no decision yet on how Kani mode represents the write error (amendment 8 forbids narrowing the arm)
Needs: supervisor decision on the D8 finding: io::Error's drop under cfg(kani) costs the verdict of #4521
Changelog: Kani mode: standard output's write under cfg(kani) is one primitive at Fd::write, Ok or a simple error (ADR-proof-kani-v1 D4 amendment 8); a harness that prints still runs CBMC out of memory on the error's drop
Issue: complete
Owner: none
Comment: #4511 the write arm moved to Fd::write (amendment 8, #4521); the probe still runs out of memory, now on io::Error's drop (D8 finding of #4521)
Friction: the probe needs a package with a non-empty src/ and the program under tests/ with a .stdout; `nikaia test --kani` on src/main.nika with a `test` block runs the plain test only, and an empty src/ fails with `src has no .nika files`
Disk freed: none
Reviewed: a850771954d6a2408cb138fc341865210047268ee1838b9dd166892c1a0f559f
Supervisor: 2026-12-21: accepted; the error representation follows in #4553 (ADR-proof-kani-v1 D4 amendment 9)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
