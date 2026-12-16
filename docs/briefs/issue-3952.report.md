Result: done
Pushed: local 2d8eaa06d9ff54772b56d4b881faebbac80ed2fd
Gate: green
Tests: new tests/compiler/tests/a_let_mut_over_a_struct_field_changes_the_place.nika fails on the unfixed compiler (NK2105 on `t.code.n` and `t.mid.code.result`, NK2108 on the `mut` parameter; the issue's probe NK1343) and passes with --both-settings after; tests/compiler --both-settings --filter view 407 passed, --filter coalesce 45 passed; root `test --std --filter grammar_` 21 passed; lower-std fixpoint (second build a no-op); cargo fmt, clippy -D warnings clean; pre-push green
Deviation: none
Found: a `let mut` over a `Vec` field of a `mut` local is still moved, not a view (Part I 6.5: a `let mut` over a place of something the function may change is a view through which a change reaches the place): `struct Code { pub items: Vec[i64], pub n: i64 }` / `fn inner() -> i64 { let mut t = Code { items: Vec(), n: 1 }; let mut xs = t.items; xs.push(4); return t.items.len() as i64 }` draws NK2105 "You're using `t.items` again, but it was bound to `xs` by a `let`", should print 1; suspected cause: `check_core_stmt_a_mut_view_of_a_struct_field` in check_core_stmt.nika takes only structs of the program (`check_core_stmt_a_lent_struct`), and collections stay on the hands-over path of `check_core_stmt_let`; settle by widening it to `Vec`/`Map` fields and running --filter view
Needs: none
Changelog: A `let mut` over a struct field is a view of the field | `let mut code = t.code` over a struct of the program in a place the function may change is now the `&mut` of the field (ADR-views-v5 D18): a change through `code` reaches `t.code`, where it drew rustc's NK1343 or NK2105; a name the body keeps still takes the field.
Issue: meets docs/issues.md (probe, governing ADR, suspected cause that held, To build, Done when)
Friction: scripts/probe.nika --file refuses a path outside the checkout, so the probe had to be copied under target/
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_let_mut_over_a_struct_field_changes_the_place.nika tests/compiler/tests/a_let_mut_over_a_struct_field_changes_the_place.stdout
Commit: A let mut over a struct field of a mut place is a view of the field
Fixes: #3952
Reviewed: 314f3f5554dfbed33900e07e13af1c490a5ed058bdb4279a26df922488ad03d7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR9ZyDyjzGL7zNznCUz
