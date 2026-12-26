1. **What cost the most:** four build cycles (lower-std, build, lower-std, about 10 min each). Each one found a new consequence of carrying list-parameter elements: a `for`-bound element was out of scope at the call; the element check refused the caller's literals; a String parameter got the "options" kind through `for a in f(dir)` (NK1343 in slot.nika). Then I had to judge the new script warnings at run time: gate's `--exact` and pre-push's forwarded `--only` would have been refused.
2. **What I looked up:** ADR-raw-sinks-1 D18 and D20 (the `.allow.toml` form); how `nikaia test --bless-stderr --filter` writes the expected output of a known test; that `FreeFunction::texts` tells a text parameter from a list parameter; and that the inline twin's whole-list check refuses even the literal `"--"`.
3. **Checks run:**
   - Run: the issue probe; the inline twin; the new test; a scan of NK1308 lines in `scripts/*.nika` and `tools/*.nika` (old binary vs new); running slot.nika and `pre-push --only version`; process_run and raw_sink with `--both-settings`; 30 other NK1308-pinning tests; pre-push, plus `--only expectations`.
   - Wasted: `nikaia test --filter raw_sink` without `--project` (it wants a nikaia.toml at the repository root). Also a polling loop I started and then killed.
4. **One change:** builder.md should say that a prover change widening a sink must be followed by the script scan and by a real run of each script it newly warns on. Under `warn`, a new compile-time warning becomes a run-time refusal in our own tools.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not name which scripts pass a list parameter into `process::run` (gate_cargo, pre_push_in_slot, slot_take, ts_git, kani run_tests). They are the regression surface.
   - `knowledge: Lowering | a raw-sink kind "options" applied to a text parameter lowers to `.iter()` on Text and is an NK1343, so a kind must check `FreeFunction::texts``.
6. **Traps for the next builder:**
   - `Fact: Core | a new NK1308 on a script under raw-sinks = "warn" is a run-time refusal: run the script's normal command (e.g. `pre-push.nika -- --only version`) before committing.`
   - `Fact: Core | let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it are red on HEAD c02cd7667 (2026-12-20), so pre-push expectations shows 981/983 without your change.`
7. **For the next builder in this area:**
   - `Fact: Raw sinks | key code: prover_walk.nika raw_sink_option_pushed, carried_param, raw_sink_part, raw_sink_carried_param; prover_state option_carried_from/option_carried_each (725ebb8a, 2026-12-20).`
   - `Fact: Raw sinks | scan of NK1308 lines over scripts/*.nika and tools/*.nika: 52 lines on HEAD c02cd7667, 82 after 725ebb8a (2026-12-20).`
