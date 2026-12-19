Result: blocked
Body: traced: winnow-grammar 9562bd0 (the pin in Cargo.toml and crates/unsafe/task-block/Cargo.toml) src/rt/stream.rs `Stream::validate` (lines 2388-2405) checks each window with `std::str::from_utf8`; winnow-grammar has no simdutf8 dependency, and its src/rt/bytes.rs (lines 66, 340, 391, 437, 549) and src/rt/reader.rs:700 use the same scalar check. The fix lives only in winnow-grammar: an optional `simdutf8` dependency (feature `simd`, as crates/unsafe/checked-text has it) and `simdutf8::compat::from_utf8` in `validate` (and the bytes.rs sites), which keeps `valid_up_to`/`error_len`, so the partial-window logic stays as is. CLAUDE.md (owner, 2026-12-08): winnow-grammar changes go through a pull request the owner merges, and Nikaia pins only a commit on its main; a builder has no GitHub to open the PR, and a branch without its PR may not be left there, so nothing was pushed or committed.
Pushed: none
Tests: none run; source read at the pinned rev 9562bd0 only, no code changed
Gate: green
Deviation: none
Found: none
Needs: owner decision: a winnow-grammar pull request (optional simdutf8 dependency, `simdutf8::compat::from_utf8` in src/rt/stream.rs `Stream::validate` and the src/rt/bytes.rs `from_utf8` sites) opened by someone with GitHub and merged to its main, then the pin moved in both Cargo.toml files and the `events.off` figure measured again
Changelog: none
Issue: broke I9: the fix needs a winnow-grammar pull request and owner merge, which no builder can do; the issue should say so and list the Nikaia-side pin bump and re-measure as its builder part; also a performance-lane topic filed in the bug lane
Owner: may a builder push a claude/* branch to keywan-ghadami/winnow-grammar for the supervisor to open its pull request, given the rule that no branch is left there without one?
Comment: #3578 Traced (not suspected): winnow-grammar 9562bd0 src/rt/stream.rs Stream::validate uses std::str::from_utf8; the crate has no simdutf8 dependency. Fix: optional simdutf8 (compat API keeps valid_up_to/error_len) in validate and the rt/bytes.rs sites, via a winnow-grammar PR, then a pin bump in Cargo.toml and crates/unsafe/task-block/Cargo.toml.
Friction: none
Disk freed: none (no build, no cache entry made)
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
