1. **Most turns:** the side effects of the fix. After the first version, `pre-push.nika` failed at run time on `argv[0]`. Later the new warnings in `scripts/tokenspeed.nika` and `scripts/release.nika` meant real run-time refusals, so I compared NK1308 counts script by script, old binary against new. A `nikaia fmt` on the two scripts turned spaces into tabs across both files, and I redid the edits by hand.
2. **Looked up:** the wording of ADR-raw-sinks-1 D18 items 3–6, including that only `"./"+x` or a path under a root clears a leading `/`. Also the two prover passes (`collecting` / `sinks`, then `raw_sink_carried_param`), how `option_lists` states work, and that `FreeFunction::texts` exists.
3. **Checks:** probe matrix on old and new binaries (useful). NK1308 counts before and after for each script (useful; this found the tokenspeed break). Test filters, clippy, pre-push with the files staged. Wasted: `nikaia fmt` on scripts that pre-push never checks, and one probe joining `Root::Dir` of an outside value, which is not proved.
4. **One change:** a builder.md rule that a prover or sink change runs `nikaia check` over `scripts/*.nika` and `tools/*.nika` on the old and the new binary and compares warning counts, because a new warning under `warn` means a run-time refusal.
5. **What the issue lacked:**
   - `knowledge: Core | a new NK1308 site under raw-sinks="warn" adds a run-time check, so a script now warned can fail on its own absolute paths or argv[0].`
   - `rules-gap`: the issue did not say whether list parameters are in scope. They hit the existing whole-list check (#2694).
6. **Traps for the next builder:**
   - `Fact: Core | pre-push checks only cargo fmt; do not run nikaia fmt on scripts/*.nika, because develop's copies are not fmt-clean and the diff becomes the whole file.`
   - `Fact: Lowering | in the prover, bind a value before calling map.insert(name, …) when name is used again in the same call, or NK2105 fires.`
   - `Fact: Core | a blessed .stderr is written only if the file exists; touch it first.`
7. **For the next builder in this area:**
   - `Fact: Raw sinks | key files: prover_walk.nika (raw_sink_option_list / raw_sink_option_pushed / raw_sink_options / raw_sink_option_items), prover_state.nika option_lists and option_carried; ADR-raw-sinks-1 D18.`
   - `Fact: Raw sinks | after the change in db6ad6fd (2026-12-06), scripts/release.nika and scripts/tokenspeed.nika give 0 NK1308; before the script fixes the new binary gave 1 and 3.`
