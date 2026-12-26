Result: done
Files: crates/nikaia-compiler/src/emit_stmt.nika crates/nikaia-compiler/src/check_core_stmt.nika (+ lowered/emit_stmt.rs, lowered/check_core_stmt.rs, lowered.rs, two tests/compiler/tests programs)
Commit: emit: a typed let over a list element or a field binds the view it lends; check: a typed let over a place is typed the view it binds, so a keeper handed it is NK1102
Body: Reproduced on HEAD 56bae2ea7 ($NIKAIA_OLD): `let v: Vec[String?] = ["a", null]; let f: String? = v[1]; println(f ?? "none")` gave NK1343 (expected `&Option` found `Option`); should print `none` (ADR-views-v5 D5: a let over a place is a view). Traced cause: the checker puts a typed let over a place into `lent_lets`, so the emitter lends the read (`&p.name`, the `&T` of `proven::read`), but `emit_stmt_annotation` (emit_stmt.nika) still wrote the owned type. The same failed for `let h: String = owned[0]`, `let q: P = qs[0]`, `let p: P? = ps[0]` and `let s: String = r.s`. Fix: a lent let's annotation is written `&T`, or left to Rust where the value is wrapped into a nullable slot. Second commit, same area: the checker bound such a name as the owned type, so `let h: String = owned[0]; all.push(h)` passed the check and failed in rustc; `check_core_stmt_let` now binds it as the view, as an unwritten let is (NK1102 with a `.clone()` help). Both were committed first as known defects and moved into tests/ by `nikaia test --known`. Commits: 4e6c0d09 and d9f5816d (emit), dabbd0cc and ebc369a7 (check).
Fixes: #4540
Pushed: local ebc369a7
Tests: both new tests failed on $NIKAIA_OLD (NK1343) and pass with --both-settings; tests/compiler filters view 438, let 136, element 144, field 306 all ok; lower-std fixpoint stable (only my lowered files moved, no tools file refused); pre-push green (expectations 978)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A typed `let` over a list element or a field (`let f: String? = v[1]`, `let q: P = qs[0]`) is now the view it reads, as the unwritten one is: it no longer fails in rustc (NK1343), and handing it to a keeper is NK1102 with a `.clone()` help (ADR-views-v5 D5).
Issue: complete
Comment: #4183 The index read into a typed `T?` (#4540) is fixed locally in ebc369a7 (emit + check); B1 can resume once the driver pushes it.
Friction: none
Disk freed: none; target/nikaia-project-tests 3.4G, / 34G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
