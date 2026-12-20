Result: done
Files: crates/nikaia-std/src/compiler/check_boundary.nika crates/nikaia-std/src/compiler/check_core_ops.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_boundary.rs crates/nikaia-std/src/compiler/lowered/check_core_ops.rs crates/nikaia-std/src/compiler/lowered/cexport_python.rs tests/compiler/tests/coalesce_jump_lends.nika tests/compiler/tests/coalesce_jump_lends.stdout
Commit: A `??` with a jump over a match arm's part lends it (ADR-279 D7)
Body: Traced: check_boundary.nika `a_coalesce_that_may_lend` lent a `??` left side only beside a viewable fallback, so `ty ?? continue` over an arm part was handed over (check_core_ops "given to `??`"), `parts_lent` dropped it and the arm bound `ty` by move, moving out of `stmt`. New `a_jump_beside_an_arm_part`: beside a jump fallback (D7, a jump leaves no value) a non-view arm part is lent, the arm binds `ref ty`. Narrowed to arm parts: lending every jump-side local gave `&&T` (E0308) on std map reads already `Option<&T>`. lower-std fixpoint: only cexport_python.rs changes (`ref result`, no copy).
Fixes: #3065
Tests: new coalesce_jump_lends (both settings) ok, on $NIKAIA_OLD it drew NK1343 "use of partially moved value: `stmt`" at `out.push(stmt)`; `--filter coalesce` 38 passed; lower-std fixpoint stable; cargo clippy --all-targets -D warnings clean; cargo fmt clean; pre-push adr-refs red only on view_changes.nika and a_list_keeping_a_lent_field_views_its_source.nika (ADR-views-v4 D37, not mine), rest green
Gate: green
Deviation: none; tr_written_name's `ref Type?` workaround in type_rules.nika left as is (removal not ordered)
Found: An arm part taken by a plain let, then the matched value used, passes the checker and rustc refuses it (NK1343), traced to no partial-move tracking of `match` arm parts, suspected check_core_flow.nika `check_core_flow_frame` (settle: a probe whether `self.handed` of the arm part marks the scrutinee partly moved); probe `struct Ty {name: String}` `enum Node { Let { names: Vec[String], ty: Ty? }, Other }` `struct Sp { node: Node }` main: `let mut out: Vec[Sp] = []; for mut stmt in stmts.drain() { match stmt.node { Node::Let { names, ty, .. } => { let t = ty; println(t == null) }, else => {} } out.push(stmt) }` gives today NK1343 "use of partially moved value: `stmt`"; should give a checker refusal of `out.push(stmt)` (use after a move, Part II ownership) or lend `ty` since `t` is only read (ADR-279 D5); `let t = ty ?? continue; take(names[0], t)` fails the same way
Needs: none
Changelog: `??` with a jump fallback over a `match` arm's part no longer moves the matched value: `ty ?? continue` lends `ty` (ADR-279 D7), #3065
Issue: wrong I7: the suspected lowering of a match binding was not the cause; the checker's lending rule `a_coalesce_that_may_lend` (check_boundary.nika) omitted the jump fallback D7 allows
Owner: none
Comment: none
Friction: scripts/probe.nika refuses a snippet file in the scratchpad (outside the working dir), so probes ran with `nikaia run` in the scratch dir; a first broader fix cost one cycle (E0308 on `Option<&T>` locals)
Disk freed: target/p3065 removed; cache target/nikaia-project-tests 2.7G kept (11G free of 252G), no new entry over 100 MB
Reviewed: 1aae4436946c615a75c3c0cece2d16fb338d01c0add337cee63450e3f702e316
Pushed: local 90d3cb77c9f571233b815ac7b40585572c5fb779
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
