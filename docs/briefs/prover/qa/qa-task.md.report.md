Result: done
Files: crates/unsafe/task-block/src/list.rs
Commit: task-block: a collect pushes item by item again, so the 1brc program costs what it did
Body: aaa92735b (#4514) sent every `.collect()` through `Extend`'s new exact-length path, and in brc LLVM then stopped inlining the chain that collects the output (+56k Ir). `from_iter_in` pushes item by item as before it; `extend` keeps its path, so k-nucleotide's gain stays. brc.nikaia was already over on develop: origin/develop's own compiler and std emit the same program and count 16,313,796 (+1.20 %); none of the lane's commits caused it.
Pushed: local 53bfda55aa1f9a22d783563961267b6036cb76c4
Tests: perfgate brc.nikaia 16267578 (+0.91), check.gate +0.45, check.chain -6.78: green; task-block check script with Miri green (30 tests); a_list_extend_writes_every_item_of_an_exact_and_an_open_iterator both settings; clippy, pre-push green
Gate: green
Deviation: a `.collect()` of an exact-length iterator no longer gets std's vectorized loop (it did only since aaa92735b); built origin/develop's compiler in a temporary directory (6 minutes, deleted) to show the red was develop's; installed miri for the updated nightly
Found: none
Needs: none
Changelog: none
Issue: complete
Friction: brc.nikaia is only 0.09 % under its limit: about 0.7 % over the baseline remains from develop's own changes since it was recorded (the winnow-grammar pin among them), and CI skips the x86 perf job, so only a lane's short check sees this basis drift; qa-input.txt did not say the row was already red on develop
Disk freed: temporary /tmp/qa-prover removed; 8.2G free, target/nikaia-project-tests 3.5G
Reviewed: 5b4dabdf17b481e891f0c30adc8e51055afff5ae36d703e5044a1678fb46927e
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
