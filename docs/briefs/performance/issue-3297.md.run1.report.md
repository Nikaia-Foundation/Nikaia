Result: blocked
Pushed: none
Tests: none run; nothing was built. Settling check only: read check_visit.nika:28-150, emit_walk.nika:55-90 and lowered/check_visit.rs:89-93 (HEAD 5f184981b)
Gate: green
Deviation: none
Found: The three gate sites #3297 names cannot be reached by a reuse that stays inside one function or loop turn, which is what its To build item 1 specifies. In each one, the list a turn drops is a callee's result that `extend` uses up, and the next list is allocated inside the next call, in another function's frame. Lowered HEAD shows it: `let mut out: Vec<&Expr> = vec![expr]; for child in check_visit_children(expr) { out.extend(check_visit_preorder(child)); } out` (check_visit_preorder, lowered/check_visit.rs:89-93). `visited_in_all` is `for each in all { out.extend(visited_in_expr(each)) }`, and `visited_in_expr` begins `let mut out: Vec[ref Expr] = [expr]`. `check_visit_children` allocates only its own `out` and drops `check_visit_one(..)` results that come from a callee. So no same-function pair exists at any of these sites, and the "gate count has fallen" Done-when cannot hold through items 1-2 as written. Getting these blocks back needs one of two things. One is handing the dropped buffer into the callee: a destination-passing lowering, a new calling convention with no decision yet. The other is the visitor rewrite of "The compiler allocates less" (#2382, open), which #3297 rules out of its own scope. Cause traced: check_visit.nika check_visit_preorder and check_visit_children, emit_walk.nika visited_in_expr and visited_in_all.
Needs: supervisor decision: either (a) close #3297 as covered by "The compiler allocates less" (#2382), which writes the visitors into one scratch list, or (b) re-scope it as an interprocedural reuse (the caller hands the buffer of the list it last dropped to the callee that builds the next one), with its own ADR, or (c) keep the reuse inside one function as written, with a new Done-when measured on programs that have same-turn pairs, since gate's three named sites have none.
Changelog: none
Issue: wrong I7: the estimate of 260 M (21 % of gate) assumes the reuse inside one function or turn catches the visitor sites, but every one of them allocates its next list in a callee, so the analysis of item 1 pairs none of them (lowered/check_visit.rs:89-93); broke I5: the Done-when ties the gate figure to a mechanism the issue did not check against those sites
Owner: none
Comment: #2382 The visitor sites #3297 aimed at (check_visit_children 87.8 k blocks, check_visit_preorder 69.3 k, visited_in_expr 55.4 k on gate) allocate their next list in a callee, so a reuse inside one function, as #3297 specifies, cannot reach them; their blocks are this issue's to remove (one scratch list or a walk with a callback).
Friction: none
Disk freed: none; target/nikaia-project-tests 1.9G, / 7.8G free of 252G; no cache entries created in this run
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Needs: #2382, #3301
