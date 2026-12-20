1. **Most turns and time:** the lower-std/build cycles, plus a false refusal I caused myself. I made `operand_proved` refuse a value that starts nothing, and `drive.nika` then drew 3 new NK1308 (`drive_lock_lane` returns `""` on refusal). Reverting that cost a whole cycle. Running the 205 touched raw-sink tests one `--filter` at a time also took long.
2. **Looked up:** where a start is found. There are two paths: at the sink (`raw_sink_first_part`, `raw_sink_option_start` and `scope.starts` in `prover_walk.nika`) and in a handed-back proof (`OutsideProof`, `prover_start` in `prover_calls.nika`). I also had to find how a `for` binding carries taint (`carried_param`, `scope.carry`) so I could copy it for match arms.
3. **Checks run:**
   - Issue probe and variant probes, on the old binary and the new one.
   - New test failed before the fix (0 NK1308) and passes with `--both-settings`.
   - `check --bounds scripts/drive.nika`.
   - NK1308 counts over `scripts/*.nika` and `tools/*.nika`, old binary against new.
   - The touched raw-sink tests, `pre-push`.
   
   **Wasted:** the first build. It came before the drive.nika check, which would have shown the false refusal by reading `drive_lock_lane` first.
4. **Biggest saver:** have the brief name both start paths (`raw_sink_option_start` at the sink, `prover_start`/`OutsideProof::first_part` for the D14 handed-back proof). Also have it say that `""` returned on a refusal path in `drive.nika` must stay proved.
5. **What the issue lacked:**
   - `broke I5`: the probe puts `{ joined() matched() direct() }` on one line, which is a parse error.
   - `rules-gap`: it does not say whether a function that hands back `""` (`lead() + outside`) is in scope. I left it as `Found:`.
   - `knowledge: Core | a written "" is skipped by raw_sink_first_part but not by literal_only or prover_start, which count it as a clean start -1`.
6. Fact lines:
   - `Fact: Core | --bless writes no .stderr for a new test until an empty NAME.stderr exists beside it.`
   - `Fact: Lowering | a view item passed into a process::run argument list draws NK1102; write tip.clone().`
7. Fact lines:
   - `Fact: Raw-sink prover | sink-side starts: prover_walk.nika raw_sink_first_part_seen and raw_sink_may_be_empty (mut_empty in prover_state.nika); handed-back proof: prover_calls.nika OutsideProof::first_part and starts_nothing, set Empty (2026-12-12, 5e85eb20).`
   - `Fact: Raw-sink prover | regression check: NK1308 count of every scripts/*.nika and tools/*.nika equal to the old binary's, and check --bounds scripts/drive.nika silent (2026-12-12, 5e85eb20).`
