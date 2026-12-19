Result: blocked
Files: none
Commit: none
Body: Reproduced on HEAD c9482f99f (target/fast/nikaia current). Lowered: `struct Node<'a> { tag: String, key: &'a str }`, `fn again<'r>(n: &'r Node<'r>) -> &'r str`, loop body `let n = Node { tag: make(w), key: w }; out.push(again(&n));` with `out: Vec<&str>` outside the loop, and no keep. Settling check of the suspected cause (buffers.nika plans no keep): the same probe with `key: make(w)` (Node has no view, so it is `'static`) gets `let n = __keep_frame.put(Node { .. })` and prints 2. So the planner does skip it, and on purpose: tether `Keep::put<B: Any + Send + Sync>` takes only `'static` values (buffers.nika `a_struct_of_views` and `buffers_view_call`: "never a `'static` buffer a keep could hold"). #3394's fix (92605852e, `made_structs` and `argument_slot`) binds such a literal in a slot beside the statement, which cannot outlive a loop turn. ADR-tether-v1 D24 says the argument moves into the keep of the frame that keeps the result, "never a copy". Meeting that needs a keep that holds non-`'static` values (a new crates/unsafe/tether API with type-erased drop and dropck soundness, miri, an ADR-218 D4 row) or a hoisted typed arena. That choice of mechanism is a design decision, not a bug fix.
Fixes: none
Pushed: none
Tests: no change made; probes only, on target/fast/nikaia built from HEAD c9482f99f
Gate: green
Deviation: none
Found: A struct of views made in a loop body whose borrowing result escapes into a keeper outside the loop draws NK1343, in both forms, on HEAD c9482f99f, no decision yet. Shape 1, a let-bound struct: `struct Node { tag: String, key: String }` `fn make(w: String) -> String { let mut g = String(); g.push_str(w); return g }` `fn again(n: Node) -> String { return n.tag }` `fn main() throws { let line = make("a <b"); let mut out: Vec[String] = []; for w in line.split(" ") { let n = Node { tag: make(w), key: w }; out.push(again(n)) }; println(out.len()) }` gives NK1343 "`n` does not live long enough" (no keep is planned). Shape 2, the literal inline (`out.push(again(Node { tag: make(w), key: w }))` in the same loop) gives NK1343 "`line` does not live long enough ... outlives `'static`" (`(&__keep_frame).put(Node{..})`, because `argument_slot` applies only to a statement-local keep). Both should print 2 (the checker accepts them, and ADR-tether-v1 D24 moves the argument into the frame's keep). Cause traced: tether `Keep::put` needs `B: Any` (`'static`), and buffers.nika plans no keep for a struct of views. Needs a decision on how to keep a non-`'static` value for the frame: a new unsafe tether API, or a typed arena hoisted before the loop.
Needs: supervisor decision
Changelog: none
Issue: wrong I7: the suspected "no keep planned in buffers.nika" holds but is on purpose; the real gap is that tether Keep::put takes only 'static values, so a struct of views cannot be kept past a loop turn
Owner: none
Comment: none
Friction: scripts/probe.nika --file refuses a scratchpad path outside the working directory ("not a relative path below the working directory"); ran target/fast/nikaia run in the scratch dir instead
Disk freed: none; target/nikaia-project-tests 550M, / 47G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Needs: #4087
