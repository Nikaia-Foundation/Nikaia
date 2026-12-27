Result: done
Files: crates/nikaia-compiler/src/check_core_expr.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_expr.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/known/a_list_end_of_nullable_elements_is_one_nullable.nika tests/compiler/tests/known/a_list_end_of_nullable_elements_is_one_nullable.stdout tests/compiler/tests/a_list_end_of_nullable_elements_is_one_nullable.nika tests/compiler/tests/a_list_end_of_nullable_elements_is_one_nullable.stdout
Commit: check: a list's first or last over T? elements is one T?, not a T??
Fixes: #4539
Changelog: none
Reviewed: 8bc0c8b5ebb812cebab1f80828a4246477e862d05ec8b5096fbfd96624b2c88e
Pushed: local 56bae2ea75033a14fd71aedba2300161a9b2aca5
Body: Two commits. (1) the known defect tests/compiler/tests/known/a_list_end_of_nullable_elements_is_one_nullable. (2) The fix. Cause, traced: check_core_expr_flat_get (check_core_expr.nika) flattened only a `get` of a `T?` value (ADR-collections-v4 D23). `Vec::first`/`Vec::last`, recognised by their method_callees key, are now flattened too, and recorded in flat_reads, so the emitter writes `nikaia_std::index::flat(v.first())`. check_core_method.nika also records an element that copies (a number, a word by its kind, a tuple of copies, a view of text) in copied_reads, so it is written `flat(..).copied()` as for a `get`. Probe `let v: Vec[String?] = ["a"]; let f: String? = v.first(); println(f ?? "none")` gave NK1103 `String??`; now it prints `a`. `v.first()?.clone()` (NK1245 before) and `v.last() ?? null` also work now. `nikaia test --known` moved the test into tests/.
Tests: the new test passes in both settings and failed on $NIKAIA_OLD with 8 errors; --filter nullable 39 ok; clippy -p nikaia-compiler clean; pre-push all green, including expectations (977 tests) and warnings; lower-std fixpoint stable after the second build. Cache target/nikaia-project-tests 3.4G, 32G free, no new entry over 100 MB
Gate: green
Deviation: none
Found: a typed `let` that keeps a list end of owned text draws NK1343 rustc `expected Option<Text>, found Option<&Text>`, where a `get` gives NK1102 with the hint `?.clone()`. Probe: `fn mk() -> String { let mut s = String(); s.push_str("a"); return s }` and `fn main() throws { let v: Vec[String] = [mk()]; let f: String? = v.first(); println(f ?? "none") }`. Run on HEAD fc8e1da0 ($NIKAIA_OLD) and on 56bae2ea it gives NK1343, and so does `Vec[String?] = [mk(), null]` with `let f: String? = v.first()` (or `.last()`, or `v.first() ?? null`) on 56bae2ea. The expected result is NK1102 "a list's end is a view of what the list keeps", as `v.get(0)` gives. Suspected in check_reads.nika a_map_read_kept, which covers only map_read_sites (that is, `get` and the brackets), not `first`/`last`. To settle, add the list ends to map_read_sites.
Needs: none
Issue: complete
Friction: none
Disk freed: none
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
