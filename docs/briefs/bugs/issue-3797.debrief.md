1. Nothing cost much: about six tool calls. The largest step was probing six neighbouring shapes (bound, made argument, loop, temporary receiver, forwarding method, field receiver) on HEAD; all passed.
2. The fixing commit, 258375e0d6 (#3798). I found it because a doc comment in `buffers.nika` names #3798; `git log --grep` for #3797 and #2570 printed nothing. I also had to work out which `target/bins/*` binary predates the fix.
3. Checks run:
   - The issue's probe on HEAD (`ho`) and on 7d3be2548b3b (NK1343).
   - The new test with `--both-settings`: green.
   - The new test on two older binaries: both refuse it with NK1106 at the trait impl, so it does not show the inherent-method failure separately; the exact probe does.
   - `pre-push`: green. No build, clippy or `lower-std`, since no compiler source changed.
   - Little was wasted: one of the two older-binary runs was redundant.
4. Have the driver run the issue's probe on HEAD's binary before starting a builder. If it passes, the brief should say "passes on HEAD, pin only" and list commits since filing that touch the traced function's file.
5. `complete`: the probe, the traced cause and the "run it on today's `develop` first" item were all there, and the cause was right for the older tree.
   - `knowledge: Probes | The driver's Found lines from one run can share a cause, so check the neighbouring issue numbers (#3797 was fixed under #3798) with git log --grep.`
6. Traps:
   - `Fact: Probes | For a fails-before run without a build, pick a binary in target/bins/<sha> for which git merge-base --is-ancestor FIX <sha> fails, and run the issue's exact probe on it.`
   - `Fact: Probes | A pin test that combines several shapes can fail on the old binary at another shape's refusal (NK1106 at a trait's from hid the inherent method's NK1343), so run the single probe there too.`
7. The brief named no topic section; I worked in views and buffers:
   - `Fact: Views and buffers | A method call's stores are read by stored_method_arguments in buffers.nika, rsrc_method_stores in views.nika and vc_kept_by_method in view_changes.nika (258375e0d6, 2026-12-23).`
