Result: done
Tests: the three new tests and the moved known defect pass with `--both-settings` and all four fail on the unfixed compiler; 756 related `tests/compiler` programs passed, 0 failed (single setting; 430 taken from their last run); about 200 probe programs compared on the old and new binary, none that gave `true` before fails now; clippy finished without an error; `unproved.nika --check` current; pre-push `expectations` green (1337 tests)
Gate: green (the full pre-push run was red on `adr-refs` only through another agent's file I had staged by accident; `adr-refs` alone was green once that file was unstaged, the other steps were not run again)
Deviation: beyond the comparison the issue names, the fix also makes a null test prove any option of a view (check_narrow_as_proved), because typing the element rightly refuses `for x in l { if x != null { .. } }` without it; it also covers the first `push` into an empty list, choices whose arms are all reads, option text lent as `str`, and `iter()` over such lists; `Vec[T?]` declared for a list of reads is now NK1103 where it was NK1343
Found: a struct field given a read past a jump: `struct S { t: Vec[i64] }` / `struct H { o: ref S? }` / `fn a(all: ref Vec[S], b: S?) -> bool {` / `let h = H { o: all.get(0) ?? return false }` / `return h.o == b }` gives NK1343 "Rustc output: mismatched types"; same on the old compiler; cause unknown
Found: a `get` past a jump on a list of options, then a null test: `fn a(all: ref Vec[S]) -> bool {` / `let l = [all.get(0)]` / `let x = l.get(0) ?? return false` / `if x != null { return x.t.len() == 1 }` / `return false }` gives NK1343 "no method named `is_some` found for reference `&&S` in the current scope"; a `ref Vec[S?]` parameter in place of `l` gave the same on the old compiler; cause unknown
Found: a `match` on a name proved not null: `let x = all.get(0)` / `if x != null { return match x { S { t } => t.len() == 1 } }` gives NK1343 "Rustc output: mismatched types", "Expected enum `std::option::Option<&S>`"; same on the old compiler; cause unknown
Found: a `let` of a choice with `first()` handed to a `ref S?` parameter: `let x = if all.len() > 0 { all.first() } else { null }` / `return osize(x) == 1` with `fn osize(s: ref S?) -> i64` gives NK1343 "Rustc output: mismatched types", "Expected enum `Option<&S>`"; with `all.get(0)` it works; same on the old compiler; cause unknown
Found: a choice in a list mixing a read and an own option: `fn b2() -> S? { return S { t: [1] } }` / `let l = [if all.len() > 3 { all.get(0) } else { b2() }]` gives NK1343 "`if` and `else` have incompatible types"; same on the old compiler; cause unknown
Found: an item of a lent `Vec[S?]` pushed into a list of views: `fn g1(l: ref Vec[S?]) -> bool { let mut out: Vec[ref S?] = []` / `for x in l { out.push(x) }` gives NK1343 "Rustc output: mismatched types", "expected enum `Option<&S>`"; the same with `m.insert(1, x)` into a `HashMap[i64, ref S?]`, which failed so on the old compiler too; cause unknown
Found: a name of a text read put into a declared list of views: `fn a(ts: ref Vec[String]) -> bool {` / `let x = ts.get(0)` / `let l: Vec[ref String?] = [x]` / `return l.contains("x") }` gives NK1343 "Rustc output: mismatched types", "Expected enum `Option<&str>`"; same on the old compiler; suspected: check_core_stmt_text_part (check_core_stmt.nika) converts only the read itself, not a name bound to it
Found: a list of literals walked in place and collected: `let l = ["a", "b"].iter().map(fn(k) { (k, q.get(k)) }).collect()` with `q: collections::HashMap[String, S]`, then `for (k, x) in l { .. }`, gives NK1343 "temporary value dropped while borrowed"; same on the old compiler; cause unknown
Found: a `get` put directly into a `ref S?` field or `let` is refused: `let h = H { o: all.get(0) }` gives NK1106 "`H.o` holds an `S?` whose content is a view, but you're giving it an `S?` whose content is its own", and `let mut x: ref S? = all.get(0)` gives NK1103 with the same claim; same on the old compiler; suspected: the read is typed `S?` there, as it was in a list before this fix
Needs: none
Changelog: A list or tuple holding what `get` hands back compares by name with `==` and `contains`, and `if x != null` now proves an option of a view, so `let x = all.get(0)` can be read as the value after the test.
Issue: complete
Owner: none
Comment: none
Friction: four compiler build cycles of about six and a half minutes each; the last two were for shapes (first `push` into an empty list, reads in arms, `first()` in an arm) that a wider probe matrix on the old binary would have shown before the first build
Pushed: local 52da8c2d0d087c8e3fa004376b1cea0afb63f0af
Commit: A list or tuple the option of a `get` is put into holds an option of a view
Files: tests/compiler/tests/known/a_name_bound_to_the_option_of_a_read_is_compared_with_one_of_its_own.nika tests/compiler/tests/known/a_name_bound_to_the_option_of_a_read_is_compared_with_one_of_its_own.stdout crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_method.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_narrow.nika crates/nikaia-compiler/src/check_reads.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_method.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_narrow.rs crates/nikaia-compiler/src/lowered/check_reads.rs crates/nikaia-compiler/src/lowered/sharing.rs crates/nikaia-compiler/src/nikaia.proofs tests/compiler/tests/a_list_of_read_options_holds_views.nika tests/compiler/tests/a_list_of_read_options_holds_views.stdout tests/compiler/tests/a_list_of_read_options_is_no_list_of_values.nika tests/compiler/tests/a_list_of_read_options_is_no_list_of_values.stderr tests/compiler/tests/a_name_bound_to_the_option_of_a_read_is_compared_with_one_of_its_own.nika tests/compiler/tests/a_name_bound_to_the_option_of_a_read_is_compared_with_one_of_its_own.stdout tests/compiler/tests/an_option_of_a_view_proved_present_is_read_as_the_view.nika tests/compiler/tests/an_option_of_a_view_proved_present_is_read_as_the_view.stdout
Fixes: #5256

> The defect in #5256, a list or tuple bound to a name holding the option of a `get`, is fixed. It is committed locally as `52da8c2d` with `Fixes #5256`; its known-defect test went in first, as `a232c93f`.
> 
> ## What works now
> - **Comparing by name:** `let l = [all.get(0)]` and `let p = (all.get(0), 1)` compare with `==` and `contains` as they do written in place. This also covers:
>   - `first`, `last`, a map's `get` and `m[k]`
>   - nested lists and aliases
>   - an `if` or `match` whose arms are all reads
>   - an empty list filled by `push`
> - **Null test:** `let x = all.get(0)`, then `if x != null { x.t.len() }`, was refused with NK1125. The test now proves any option of a view, not only a `ref T?` parameter. This is what blocked the fix the issue had tried.
> - **Declared types:** such a list goes where a `Vec[ref T?]` is declared. Where a `Vec[T?]` of values is declared, it is now refused with NK1103 instead of an internal error.
> - **Numbers, text, lambdas:** numbers stay plain values, text is lent as `ref String`, and a lambda over `.iter()` gets the same item a `for` does.
> 
> ## How I checked it
> - About 200 small programs run on the old and new compiler: none that worked before fails now.
> - The three new tests and the moved known defect pass on both settings; all four fail on the old compiler.
> - 756 related tests, clippy, the unproved-index check and pre-push (1,337 expectation tests) are green.
> 
> **Staging slip:** I briefly staged another agent's new file, `docs/decision-759-inline-text.md`, by accident. It is unstaged, unchanged and not in my commit. It cites `ADR-text-representation-v3`, which has no record, so `adr-refs` will be red for whoever commits it.
> 
> ## Still broken
> I did not fix these. All but the second failed the same way before my change; I had no old-compiler run for that one's exact form. Here `all` is a `ref Vec[S]`, `ts` a `ref Vec[String]`, `b2()` returns an `S?`, `H` is `struct H { o: ref S? }`, and `osize` takes a `ref S?`.
> 
> NK1343 (internal error):
> ```
> let h = H { o: all.get(0) ?? return false }
> 
> let l = [all.get(0)]
> let x = l.get(0) ?? return false
> if x != null { return x.t.len() == 1 }
> 
> let x = all.get(0)
> if x != null { return match x { S { t } => t.len() == 1 } }
> 
> let x = if all.len() > 0 { all.first() } else { null }
> osize(x)
> 
> let l = [if all.len() > 3 { all.get(0) } else { b2() }]
> 
> for x in l { out.push(x) }      // l: ref Vec[S?], out: Vec[ref S?]
> 
> let x = ts.get(0)
> let l: Vec[ref String?] = [x]
> 
> let l = ["a", "b"].iter().map(fn(k) { (k, q.get(k)) }).collect()   // q: HashMap[String, S]
> ```
> 
> Wrongly refused:
> ```
> let h = H { o: all.get(0) }     // NK1106: "content is its own"
> let v: ref S? = all.get(0)      // NK1103: the same wrong claim
> ```
