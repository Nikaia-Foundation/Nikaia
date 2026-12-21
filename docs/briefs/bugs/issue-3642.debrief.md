1. **Most cost:** almost none. The probe passed on the HEAD binary in the second call. The only extra step was finding a binary from before the fix: `target/bins/<HEAD~1>` didn't exist, so I used a0359e936's binary instead.
2. **Looked up:** nothing beyond the facts list. Seeing that HEAD's commit fixed #3640 was enough to tell me the fix had come under another issue.
3. **Checks run:** the probe on the HEAD binary and on the pre-fix binary, the new test with `--both-settings`, `pre-push.nika`, and the `commit.nika` dry run. None were wasted. I skipped the build, `lower-std` and clippy on purpose, because I changed only tests.
4. **One change:** when the driver writes the brief, it could check whether HEAD's own commit touches the file the issue traces (here `check_core_ops.nika`) and say so. That would point straight to "probe first, pin only".
5. **What the issue lacked:** `complete`. The Found line had the probe, the expected output, a traced cause and the file. Its first *To build* item covers the case where a later fix already makes the probe pass.
6. Fact: Core | `target/bins/` keeps binaries only for some commits, not every parent, so for a fails-before run use the newest binary there that predates the fixing commit (`ls -t target/bins`), checking its sha against `git log`.
7. Fact: none
