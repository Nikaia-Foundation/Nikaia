Result: partial
Files: crates/nikaia-std/src/io.rs
Commit: Kani mode: standard output's write error is a plain type under cfg(kani) (ADR-proof-kani-v1 D4 amendment 9, ADR-platform-layer-v1)
Body: Platform arm (ADR-platform-layer-v1), Rust for #557/#125. io.rs names the write error once: `#[cfg(not(kani))] type WriteError = std::io::Error` (normal build unchanged, D1), `#[cfg(kani)] struct WriteError(&'static str)` with Display; `write_error(msg)` builds either (`io::Error::other` outside kani). Buf::kept/failed, kept_taken, empty, spill, unit_ended, Fd::file, descriptor_taken, the three Fd::write arms and ENDED carry WriteError; print_error takes `impl Display` (stderr still hands it an io::Error); "lost failure" and the three "formatter error" sites go through write_error. Fd::write's cfg(kani) arm stays arbitrary between Ok(()) and Err(write_error("other error")) (amendment 8, not narrowed). Items 1-3 built; Done when not reached: the probe now runs out of memory on another cost (Found).
Part: #4553
Tests: cargo check and clippy -p nikaia-std --all-targets -D warnings clean, cargo fmt --all; tests/compiler --filter print/stdout/pipe/closed_reader/flush: 47 passed, 0 failed; pre-push green (expectations 976). Kani, probe of #4553 (tests/shown.nika, stdout 5, package shownprobe with src/lib.nika `pub fn one() -> i64 { 1 }`), `nikaia test --kani --project .` under ulimit -v 7812500 on this tree (ed507bf35 + this change, 2026-12-21): `CBMC failed with status 6` (out of memory) after 567 s; the same crate by hand with `cargo kani ... --verbose`: out of memory after 568 s, no io::Error or Backtrace unwinding left
Gate: green
Deviation: To build item 1 measured in the checkout's working tree, not a scratch copy: run 1 already measured the scratch copy (no verdict in 1800 s at 18cf61d43), and HEAD since gained amendment 10's locks
Found: Kani D8, the probe `fn shown(n: i64) throws { assert(n >= 0 && n < 1000); println(f"{n + 1}") }` + `fn main() throws { shown(4) }` as tests/shown.nika (stdout `5`), `nikaia test --kani --project .` under ulimit -v 7812500, with amendments 9 and 10 in place (2026-12-21, ed507bf35 + the commit above): `CBMC failed with status 6` (out of memory) after 567 s, where it should give VERIFICATION SUCCESSFUL (#4553 Done when). The verbose symex log holds 888 `Unwinding loop core::slice::memchr::memchr_naive`, 272 `memchr_aligned`, 272 `memcmp`, 16 `CharSearcher::next_match`, 19 `PadAdapter` and 16 `std::fmt::write` recursions, and Kani warns of 2 unsupported foreign functions. Suspected: environment reads on the print/throw path, `std::env::var("NIKAIA_TRACE")` in error.rs:36 (removed by amendment 11 point 1, #4561) and `std::env::var_os(PATH_VAR)` in rt/config.rs:75 (getenv's arbitrary C string scanned by memchr); settle with the probe after #4561's arm, then with config.rs's read cut under cfg(kani); no decision yet for config.rs
Needs: #4561
Changelog: Kani mode: standard output's write error is a plain message type under cfg(kani), so CBMC no longer meets io::Error's packed representation; the normal build keeps io::Error
Issue: wrong I7: amendment 9 alone does not give the verdict (run 1 and this run); the remaining cost is outside the write error, so Done when needs #4561's arm too and should have said so
Comment: #4521 With amendment 9 built (write error a plain type under cfg(kani)) and amendment 10's locks, the probe runs out of memory after 567 s, now in core memchr/memcmp (suspected env reads: error.rs NIKAIA_TRACE, rt/config.rs); no io::Error or Backtrace left in the symex log (2026-12-21)
Friction: none
Disk freed: removed my Kani test place (~/.cache/nikaia/test-places/e3262d1e71a69226); target/nikaia-project-tests 1.7G, / 7.9G free, no new cache entry over 100 MB
Reviewed: d41157b37e50b304284105efdb2d0d859f7beddb8d48c38f8679562b27d65dd2
Pushed: local 6f28283a9e2a127d8e663eb821d4524be102edf8
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhejHSW9Jcz2yNowjhH
Needs: #4561
