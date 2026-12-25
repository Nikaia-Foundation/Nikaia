Result: done
Files: crates/nikaia-compiler/src/prove_terms.nika crates/nikaia-compiler/src/surface.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/prove_terms.rs crates/nikaia-compiler/src/lowered/surface.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs
Commit: check.gate inside its bound again: one byte is looked for before a property mark or a path is searched for
Body: check.gate was +2.37 % per token over its row (release). `property_base` and `last_segment` look for `@` / `:` first, so most names set up no substring searcher; same output, walk version 53.1 (proves nothing else). Release: +1.81 % per token; fast build 1137.3 M -> 1131.3 M instructions.
Pushed: local ef9e7da01c98118aa2b7f4985585029060231afc
Tests: perfgate --only brc.nikaia,check.gate,check.chain,fannkuch-redux-v3.nikaia,reverse-complement-v3.nikaia green (check.gate 1120402294, before the walk-version line); test --filter propert 11 passed; clippy green; pre-push green (expectations 1141); ledgers --check current
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: check.gate sits 0.2 % under its 2 % per-token bound after this fix, so the lane's next compiler or std.contracts growth turns it red again; the green mark at 19b884cc was already close to it.
Disk freed: none
Reviewed: c5eceb2166eb4d0c72fd91b4a6045a3f6c2a63db406bd538def94f7ba6e558ef
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
