Result: blocked
Files: none
Commit: none
Body: Nothing committed. Item 1 (a path under fs::Root::Anywhere) has a way to build: the claim prover's NK1308 path site, keyed by the sink call's node, carried into CheckFacts (ProverWalk -> prove.rs Proved -> check/host.rs -> check_walked_proved; the two Rust adapters forward one field, as `outside` does for ADR-396 D5), and the emitter turns that call's Anywhere root into Dir(".") (a runtime/paths.nika helper), so the call throws io::IoError::Outside. Not started, because item 2 needs a decision first and the brief's rule ends the run on a kind-2 gap.
Pushed: none
Tests: probes only, target/fast/nikaia at HEAD 96d1ce0d7; nothing built, no tests run
Gate: green
Deviation: none
Found: html::Raw under `--raw-sinks=warn` has no call that throws where its markup is written, so ADR-raw-sinks-1 D7 ("html::Raw checks where its markup is written, a call that throws") cannot be built, no decision yet: `use std::html` / `use std::cli` / `fn page(markup: html::Raw) -> String { return dsl html { <div>{markup}</div> } eod }` / `fn main() throws { let mut name: String = "<b>"; for a in cli::args() { name = a }; let raw = html::Raw(f"<p>{name}</p>"); println(page(raw)) }`, run as `nikaia run --raw-sinks=warn src/main.nika -- '<script>'` in a package `p` with no dependencies, gives warning NK1308 and then `<div><p><script></p></div>`. D7 wants a throw there. The `dsl html` template returns String without `throws` (emit_core_leaves.nika emit_core_template_segments writes `__html.push_str(&html::Render::render(..))`, and html.rs Render::render is infallible), and std::html declares no error type. Open questions: does the template throw, does the html::Raw construction throw at the site, or does the value carry the breach, and with which error?
Needs: supervisor decision
Changelog: none
Issue: broke I5: the issue says a breach at html::Raw throws "where it is written", but no throwing write and no html error type exist today, and it does not say this is a gap to decide first; broke I7: "Today Root::Anywhere resolves nothing at run time" is right (probe: `nikaia run --raw-sinks=warn` of `fs::read(name, fs::Root::Anywhere)` with name `../x` from cli::args prints NK1308 then `read 3`), but the issue does not say how the prover's unproved site reaches the emitter. The claim prover's NK1308 sites are not in CheckFacts today, so a check at the call needs that channel, and that channel touches the Rust adapters prove.rs and check/host.rs
Owner: none
Comment: #2524 Run blocked on item 2: D7 says html::Raw "checks where its markup is written, a call that throws", but the `dsl html` template returns String without throws and std::html has no error type, so a decision is needed (the template throws, or the html::Raw construction throws at an unproved site, or the value carries the breach, and with which error). Item 1 could be split out and built now: carry the claim prover's NK1308 path sites (by the call's node) into CheckFacts and have the emitter confine that call's Anywhere root to Dir("."), which throws io::IoError::Outside. That forwards one field through prove.rs Proved and check/host.rs, which is Rust plumbing to name for the Rust inventory issue (#557).
Friction: none
Disk freed: none; target/nikaia-project-tests 1.3G, / 14G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
Needs: #2650
