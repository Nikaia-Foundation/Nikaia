Result: done
Files: crates/nikaia-std/src/compiler/prover_calls.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_calls.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/an_empty_text_or_a_match_binding_proves_no_start.nika tests/compiler/tests/an_empty_text_or_a_match_binding_proves_no_start.stdout tests/compiler/tests/an_empty_text_or_a_match_binding_proves_no_start.stderr
Commit: Raw-sink prover: the empty text and a match binding prove no start (ADR-raw-sinks-1 D18)
Body: A written "" or a name bound to it (let, or one value of a mut: mut_empty) is skipped when the start of an argument is found, at the sink (raw_sink_first_part_seen) and in a handed-back proof (OutsideProof::first_part, set Empty); a match arm's names take the scrutinee's taint, source and carried parameter, as a for binding does.
Fixes: #2919
Tests: new an_empty_text_or_a_match_binding_proves_no_start (7 NK1308: joined, f-string, chained, mut, handed, matched, matched let; twins "./" and match "HEAD" silent) failed on the unfixed binary (0 NK1308), passes --both-settings; issue probe warns at joined/matched/direct; check --bounds scripts/drive.nika no new NK1308; NK1308 count of every scripts/*.nika and tools/*.nika equal to the old binary's; 205 raw-sink tests (--filter, one setting) all pass
Gate: green
Deviation: none
Found: a function handing back "" still proves the start of a join it leads: `use std::cli` `use std::process` `fn lead() -> String { return "" }` `fn called() throws { process::run("git", ["show", lead() + (cli::args().nth(1) ?? "")]) }` `fn main() throws { if cli::args().len() > 7 { called() } }` gives `Checked ... exit 0` with `nikaia check` on HEAD+fix, should warn NK1308 (ADR-raw-sinks-1 D18 item 1: the start is the outside argument); suspected prover_start (prover_calls.nika) counts `""` as literal_only start -1 and ProverOutside::start_of has no "may be empty" fact for the caller to skip the call; check: a set of functions with an empty-starting value, read in raw_sink_may_be_empty and OutsideProof::starts_nothing
Needs: none
Changelog: Raw-sink prover: an empty text proves no start — `"" + outside`, `f"{empty}{outside}"`, a name bound to "" and a match arm's binding of an outside value now warn NK1308 at process::run (ADR-raw-sinks-1 D18).
Issue: ok
Friction: the issue's probe puts `{ joined() matched() direct() }` on one line, a parse error; split it to run it
Disk freed: none; target/nikaia-project-tests absent, / 5.5G free of 252G (86% used), no new cache entry over 100 MB
Reviewed: 99b183e98a0e8f40b97560aae2585aeea505d01e58e55003b5287f18af51055d
Pushed: local 5e85eb209cdb19759c892212102cda85f8dabe78
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
