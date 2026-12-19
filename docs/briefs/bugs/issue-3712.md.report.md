Result: done
Files: crates/nikaia-compiler/src/check_compare.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_compare.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_struct_named_seen_leaves_std_seen_ordered.nika tests/compiler/tests/a_struct_named_seen_leaves_std_seen_ordered.stdout tests/compiler/tests/known/a_struct_named_seen_leaves_std_seen_ordered.nika tests/compiler/tests/known/a_struct_named_seen_leaves_std_seen_ordered.stdout
Commit: check_compare: std's Seen[T] stays the container beside a program's own struct Seen
Body: Cause traced: CheckComparable.named in check_compare.nika (since 296e3f6de) asked every `Seen` by the program's own struct's fields once the program declared `struct Seen`, so `SharedMut.get()`'s `Seen[i64]` was asked as the user struct (a SharedMut field, no order) and `>` drew NK1188; hash_parts_named had the reverse slip (a declared `struct Seen` was walked as the container). New `container(name, args)` decides both: a container name is the program's own type only where its declared parameter count matches the arguments. Probe: `struct Seen { a: SharedMut[i64] }` + `println(f"{s.a.get() > 0}")` gave NK1188, now prints `false` (same as the program with the struct named Foo; Part I 2.2 reserves no such name). check_core_call_on.nika:439 was not the cause.
Fixes: #3712
Tests: known test committed first (d33f60ce, fails on the unfixed binary with NK1188), moved by `nikaia test --known`; `nikaia test --both-settings --filter a_struct_named_seen` 2/2 ok (incl. 296e3f6de's map-field test); neighbour probes (Vec[Seen], HashMap[Seen, i64] key, field order) ok; lower-std fixpoint stable; pre-push green, expectations 970 green; no Rust changed (no clippy).
Gate: green
Deviation: none
Found: A user struct named `Locked` or `TaskHandle` is an internal compiler error: `struct Locked {\n\ta: i64,\n}\n\nfn main() throws {\n\tlet s = Locked { a: 1 }\n\tprintln(f"{s.a}")\n}` gives `error[NK1343]: Internal compiler error.` rustc `the trait bound \`Locked: Clone\` is not satisfied` (Required by a bound in `Copy`), same for `TaskHandle`; the program named `Shared` prints `1`, and Part I 2.2 reserves no such name; suspected COMPARE_UNCOPIED in crates/nikaia-compiler/src/check_compare.nika (names `Locked`/`TaskHandle`, so the clone check says no while Copy is still derived), check: ask `clones` of a declared struct by its fields as `container()` now does
Needs: none
Changelog: a program's own `struct Seen` no longer makes std's `Seen[T]` (what `SharedMut.get()` hands back) lose its order
Issue: wrong I7: the suspected check_core_call_on.nika:426 was not involved; the cause was CheckComparable.named's struct-wins rule in check_compare.nika
Comment: none
Friction: the first pre-push run was cut by the session end; fmt of check_compare.nika reformats pre-#2976 `if` heads, which I left out by hand
Disk freed: none (target/nikaia-project-tests 765M, / 44G free, no new entry over 100 MB)
Reviewed: 2ed3293c452ef6c7ed53aedb054933510c34a17893474ec4a686a656254d6daa
Pushed: local eac2dc6f9214f17a7b90b749bd5b087c63ab63e6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
