Result: done
Files: crates/nikaia-compiler/src/bounds_report.nika crates/nikaia-compiler/src/bounds_rules.nika crates/nikaia-compiler/src/bounds_shape.nika crates/nikaia-compiler/src/bounds_walk.nika crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_report.rs crates/nikaia-compiler/src/lowered/bounds_rules.rs crates/nikaia-compiler/src/lowered/bounds_shape.rs crates/nikaia-compiler/src/lowered/bounds_walk.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/bounds_trace_all.nika tests/compiler/tests/bounds_trace_all.stdout tests/compiler/tests/bounds_census.nika tests/compiler/tests/bounds_census.stdout
Commit: Bounds: --bounds-trace all traces every line, with the census of each goal
Body: `--bounds-trace all` (or `FILE:all`) walks once and prints each line's rows under its own header (a third number in the asked bytes marks the mode; rows carry `@at:N;`). Each goal gets `census:`: proved by the cheapest form of facts (interval, difference, octagon, two names with factors, linear, not linear, with `||`/`!=`), asked again through the raw solver outside the book; an open goal names each unknown name's kind (length, element read, field, parameter, call's result, loop counter, pattern binding, other; BodyShape.kinds) and whether the open part reads it. WALK_VERSION 3.4: proves the same.
Part: #4014
Changelog: Bounds: `check --bounds --bounds-trace all` traces every line of a file in one walk, and names for each goal the cheapest form of facts that proves it, or the kind of each name an open goal knows nothing of (#4014)
Reviewed: 9767b3005d75216e6a6064a01b7db43a3860e9ce4a5ffd5a169222303299fffd
Pushed: local 39258294ed1a33e4b3fc78cff137ce27bb28a657
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
