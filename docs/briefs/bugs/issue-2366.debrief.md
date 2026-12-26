1. **Most turns:** the empty `.stderr`. The first `--bless` wrote no `.stderr`, so the new test passed on the unfixed binary as well. It only failed there after I touched an empty `.stderr` and blessed again. After that came the NK1102 refusal of `key != "main"` (`String?` against a view), which needed `(key ?? "") != "main"`.
2. **Looked up:** where pass 1 (carry to callers) and pass 2 (report) split in `raw_sink_part`, and `ProverWhere`'s fields, which I found myself in `prover_walk.nika` and `prover_state.nika`. I also read ADR-396 D6 and D8 to decide whether a pub index without an `assert` was a Found. D8 switches D6 on in stages, so it was not.
3. **Checks:** the old-binary probe, the new test against `$NIKAIA_OLD`, the raw-sink, library and dependency filters with `--both-settings`, the `lower-std` fixpoint, clippy and pre-push. Clippy was wasted: no Rust was changed by hand, and the lowered `.rs` passed anyway. Re-probing the ADR-396 index case cost turns for a non-Found.
4. **One change:** builder.md should say that a test with an expected refusal or warning needs an existing (empty) `.stderr` before `--bless`, or bless will not write it.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, seeding pub parameters as outside sources in `prover_function`, is not the fix; it would taint what `assert` preconditions prove. The fix is a pass-2 report in `raw_sink_part`.
   - `knowledge: Lowering | in .nika, comparing a String? with a literal draws NK1102; write (x ?? "") != "lit"`.
6. **Traps:**
   - `Fact: Core | nikaia test --bless writes a .stderr only when the file already exists; touch an empty one first, or a warning test passes on any binary.`
   - `Fact: Lowering | a String? compared with a string literal draws NK1102 ("compares String? with a view of a String"); unwrap with ?? first.`
7. **Work area (raw sinks, a new section):**
   - `Fact: Raw sinks | the files are prover_walk.nika (raw_sink_part: pass 1 carries ParamSinks of free functions to callers, pass 2 reports NK1308) and prover_state.nika (ProverWhere.public marks a pub function's body, not main's nor a test's; added 2026-11-22, commit 9aa6cf48).`
   - `Fact: Raw sinks | NK1308 is a warning under raw-sinks = "warn"; the [allow] key is parsed from the finding's help text, so a new note goes into notes[0], never into the help (2026-11-22, 9aa6cf48).`
   - `Fact: Raw sinks | the touched tests are tests/compiler --both-settings with the filters raw_sink, outside, path_guard, root, guarded, process, library, dependency, all green on 2026-11-22 at 9aa6cf48.`
