Result: done
Files: crates/nikaia/src/contracts/panics.rs
Commit: panics: each file's offered derivations are worked out on every core
Body: the `offered` loop of `panics::infer` runs through `crate::proofs::in_parallel`, answers in unit order; no switch for a serial run reaches `infer` (its finding and proving phases take none either), and `in_parallel` runs on the calling thread at one unit or `NIKAIA_LOWER_THREADS=1`. The `free` loop stays serial: 2 ms for the compiler package's 293 files. No new Rust logic: the existing serial loop handed to the existing thread helper.
Fixes: #5017
Tests: loop alone, timed by a temporary trace (removed) in one cold `lower-std`, compiler package, 4 cores: 3.78 s and 4.15 s serial, 1.07 s and 1.15 s parallel. `panics` lap of the compiler package, cold (fresh salt, empty XDG_CACHE_HOME, each binary on the tree it was built from), 4 runs each, interleaved: before 51.5, 48.0, 52.3, 57.1 s (mean 52.2), after 52.4, 47.3, 49.5, 48.8 s (mean 49.5); the runs overlap, single laps vary by more than the 3 s gained, so the loop's own figure is the reliable one. Output of all these runs byte-identical over `crates/` and `packages/` (lowered/*.rs, nikaia.proofs, ledgers), panics.rs itself aside; `lower-std` in the checkout changes nothing; `it` panic_never:: and units::contracts:: 4 passed; tests/compiler --filter panic --both-settings 12 passed; clippy, fmt, pre-push (expectations 1086) green. No new test: no behaviour changes
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `lower-std` and package builds work out which derived preconditions each file offers the others on every core (compiler package, 4 cores: about 4 s -> 1.1 s of the `panics` pass).
Issue: rules-gap: *Done when* asks for a drop of the whole `panics` lap, whose cold runs vary by up to 9 s, for a gain of 3 s; a criterion on a lap should name the part's own time or the number of runs. Fact: Measuring | a fresh `NIKAIA_LOWER_CACHE_SALT` alone is not cold: `~/.cache/nikaia/walks` is not keyed by it, so a second run of the same binary took the compiler's `panics` lap from 45.9 s to 22.1 s (2026-12-24, 7c110b589); use an empty `XDG_CACHE_HOME` per run. Fact: Measuring | give each binary of an A/B a `--sysroot` copy with its own sources: on another tree `lower-std` prints `every file's bounds are walked: crates/ is not what this compiler was built from (#4715)`, skips the second copy of each walk (2961 files in `walks/` instead of 5922), and the lap looked 7 s faster than it is (2026-12-24)
Friction: the two measuring traps above cost two rounds of cold runs (about 25 minutes); docs/builder-facts-lookup.md (*Measuring*) calls a fresh salt "uncached" and "the cold figure"
Disk freed: scratch trees, caches and binaries under /tmp/i5017 deleted; target/nikaia-project-tests 2.2G, / 7.7G free
Reviewed: c5f39e98a4105d10a41bd34192244c86fb27e8f094b709925ca822b2f566af88
Pushed: local 6c19dcb1d786f1e4d807ed7a833086ac2497d93f
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
