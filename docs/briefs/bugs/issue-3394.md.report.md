Result: done
Files: crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/emit_core_args.nika crates/nikaia-std/src/compiler/emit_keeps.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/emit_core_args.rs crates/nikaia-std/src/compiler/lowered/emit_keeps.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_struct_of_views_made_in_the_call_the_result_borrows_lives_as_long_as_the_result.nika tests/compiler/tests/a_struct_of_views_made_in_the_call_the_result_borrows_lives_as_long_as_the_result.stdout tests/compiler/tests/a_struct_with_a_text_field_made_in_the_call_lives_as_long_as_the_result.nika tests/compiler/tests/a_struct_with_a_text_field_made_in_the_call_lives_as_long_as_the_result.stdout
Commit: Bind a struct of views made in the call the result borrows in a slot beside the statement
Body: buffers.nika made_arguments records each struct literal argument made in a call that the result borrows (new BufferPlan.made_structs, by node), also for a result that may borrow text (contract.mixed "<result>", EitherText). emit_keeps.nika declares `let __made_<node>;` beside the statement's keep, and emit_core_args.nika writes the argument as `{ __made_<node> = Lit; &__made_<node> }` instead of `Keep::put` (Keep::put needs 'static) or a dropped `&Lit` temporary. Only where the struct is lowered with a lifetime and its keep is the Local one of the call's own statement. Two literals under one shared key (#678) get one slot each.
Fixes: #3394, #3183
Pushed: local 92605852ed8bba1390e88d4eaf9b80fe1b370e44
Tests: 2 new tests/compiler programs pass --both-settings; both FAILED on $NIKAIA_OLD (9c755cb97: "line does not live long enough", "temporary value dropped while borrowed"); filters made_in_the_call 5, struct_of_views 6, kept_beside 25 pass; probes p1, p2 and #3183's call form print expected lines; lower-std fixpoint stable (second lower-std rewrote nothing); pre-push green
Gate: green
Deviation: none
Found: A struct of views made by a local binding whose borrowing result is pushed into an outer Vec fails rustc (HEAD 9c755cb97 + this fix): `struct Node { tag: String, key: String }` `fn make(w: String) -> String { let mut g = String(); g.push_str(w); return g }` `fn again(n: Node) -> String { return n.tag }` `fn main() throws { let line = make("a <b"); let mut out: Vec[String] = []; for w in line.split(" ") { let n = Node { tag: make(w), key: w }; out.push(again(n)) }; println(out.len()) }` gives NK1343 "`n` does not live long enough", should print 2 (the checker accepted it); cause suspected in buffers.nika (no keep planned for a local struct of views whose view escapes into an outer keeper; check: dump the plan of main)
Found: The call form of the same program, `for w in line.split(" ") { out.push(again(Node { tag: make(w), key: w })) }` (same Node, make, again, main otherwise), gives NK1343 "`line` does not live long enough ... outlives 'static", should print 2; traced: the argument's keep is KeepAt::Frame (`__keep_frame`, buffers.nika decide_source, outer keeper `out`), and emit_core_args.nika writes `(&__keep_frame).put(Node{..})`, which needs 'static; the slot of #3394 holds only for a keep beside the call's own statement, a frame-long struct of views needs a decision on where it lives (no decision yet)
Needs: none
Changelog: A struct literal holding text views, made in a call whose result borrows it (`again(Node { tag: make(w), key: w })`), now lives as long as the result instead of failing to compile (NK1343).
Issue: ok
Owner: none
Comment: #3183 the call form `let a = again(Node { tag: make(w), key: w })` now prints its lines (fix for #3394, test a_struct_of_views_made_in_the_call_the_result_borrows_lives_as_long_as_the_result)
Friction: scripts/probe.nika refuses an absolute scratchpad path ("not a relative path below the working directory"); probes copied to target/i3394
Disk freed: 0 (cache 1.9G, / 9.2G free of 252G, no new cache entry over 100 MB)
Reviewed: 483cf9c1605482f4e059b9de175be3a72f5ebc451231ecef0bd2c659178ab041
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
