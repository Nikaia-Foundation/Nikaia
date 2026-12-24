Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs tests/compiler/tests/a_view_of_text_a_std_method_made_is_kept.nika tests/compiler/tests/a_view_of_text_a_std_method_made_is_kept.stdout
Commit: A let bound to the owned text a std method hands back is this frame's buffer
Body: Cause traced: buffers.nika text_by_every_method gave up (null) as soon as std had a method by the called name, so `let t = s.replace(")", ""); return t.trim()` never made `t` a buffer of the frame, nothing put it in the caller's keep, and rustc refused the lowered `t.trim()` (NK1343 "cannot return value referencing local variable `t`"). Now this package's and std's candidates by that name are judged alike: when each hands back the same owned text and takes no keep, the let is a buffer and is lowered as `__keep.put_viewed(...)`, the same as for a user fn that returns String. Fixed shapes: replace, replacen, to_uppercase, repeat, a field receiver (`line.text.replace`), and `let r = t.trim(); return r`. Probe `fn first(s: String) -> String { let t = s.replace(")", ""); return t.trim() }` + `fn main() throws { println(first("(sat) ")) }`: before NK1343, now prints `(sat`.
Fixes: #2688
Pushed: local 70fe9f320ed69198899b82943e12dc487ed78f91
Tests: new tests/compiler/tests/a_view_of_text_a_std_method_made_is_kept FAILED on $NIKAIA_OLD (NK1343, 5351fd19d) and passes --both-settings on the new build; nikaia test --filter kept (105), buffer (23), trim (4) all ok; lower-std fixpoint: second run left only lowered/buffers.rs and lowered.rs changed; cargo clippy --all-targets -D warnings and pre-push run before commit
Gate: green
Deviation: none
Found: `let t = xs.join(", "); return t.trim()` with `fn first(xs: Vec[String]) -> String` and `fn main() throws { println(first(["a ", "b "])) }` still gives NK1343 "Rustc output: cannot return value referencing local variable `t`" on a binary built from this fix; it should print `a , b` (the joined `"a , b "` trimmed) the way `replace` does now (#2688). Cause traced: crates/nikaia-std/src/compiler/buffers.nika text_by_every_method judges every method named `join`, and std also has `fs::Root::join`, `fs::Path::join`, `TaskHandle::join` and `task::ChildHandle::join`, none of which hands back text, so it answers null. Fixing it needs the receiver's type, which BufferAsk does not carry (the emitter reads it from facts.method_callees).
Needs: none
Changelog: A view of text that a std method made (`let t = s.replace(..)`, `to_uppercase`, `repeat`, `replacen`) can now be returned: before, Rust refused the program (NK1343).
Issue: wrong I5: the Found expected `(sat)`, but `"(sat) ".replace(")", "")` trimmed is `(sat` (its own working form, built with push_str and no replace, prints `(sat)`); wrong I7: the file was right but the suspected functions (decide/plan_of) were not the cause; made_here's text_by_every_method in buffers.nika was
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 556M, / 11G free, no new entry over 100 MB)
Reviewed: 4c2ed853136d22578cc07bf90f143ee78ce3e87309c4808c46a4aeb7784d3a96
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
