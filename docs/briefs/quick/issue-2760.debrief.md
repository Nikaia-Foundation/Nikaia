1. **What cost the most:** nothing much. The run took 6 tool calls. Most of that went to settling that the issue was already fixed: I ran the probe, grepped for where the message comes from, and ran `git log -S` on the message text.
2. **What I looked up:** the fixing commit. The issue named #2516 as its source but did not name #2751, which it duplicates. With `Duplicate of #2751` in the brief, the run would have needed one test call.
3. **Checks run:**
   - the binary-vs-HEAD check, which was needed;
   - the probe with no `src/` and again with an empty `src/`, which was needed;
   - `git log -S` on the message, which was what found the fix;
   - the filtered `nikaia test`, which was needed;
   - the disk figures.

   None was wasted. `git log --grep='#2760'` found nothing, because the fix says `Fixes #2751`.
4. **One change:** before a brief is queued, the driver could run the issue's probe on develop, and grep `git log` for the probe's error text. That would have kept this already-fixed duplicate out of the queue.
5. **What the issue lacked:**
   - `broke I5`: the issue was filed (or kept open) after its fix landed under #2751, and nobody checked it against develop.
   - `wrong I7`: it suspected `modules_package_at` in `modules.rs`. The real cause was in `project_members_crate_root_of` in `project_members.nika`. The issue did mark this as suspected, not traced.
   - `wrong I5`: it expected "an NK diagnostic", but the empty-`src/` refusal it points to has no NK code.
6. Fact: Core | `git log --grep='#N'` misses a fix filed under a duplicate issue number; also run `git log -S'<the probe's message text>'` before planning.
7. Fact: none
