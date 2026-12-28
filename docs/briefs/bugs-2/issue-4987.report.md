Result: done
Tests: new test `a_comptime_parameter_of_a_function_in_another_file` failed on the unfixed compiler (`issue: exit 101`, NK1343) and passes now; `nikaia test --both-settings` with filters `comptime` (68 passed, 3 failed only on the renamed copies; after re-recording, filter `a_comptime_` 37 passed, 0 failed, and `a_method_comptime_parameter_is_bound_by_its_copy` passed), `a_function_over_a_field`, `a_shape_walk`, `grammar_of_another`, `regex` all ok; filter `value` 296 passed, 1 failed, and that one (`a_types_rule_is_a_fact_of_a_value_read_as_a_field_of_another`) fails on `$NIKAIA_OLD` too; second `lower-std` changed no lowered file; clippy exit 0; `unproved --check` current
Gate: green
Deviation: copies are named by a digest of their values instead of a counter, since the calling and the declaring file must arrive at one name, so two existing tests' `.stdout` were re-recorded and the search text of `a_comptime_maybe_self_makes_a_copy_per_receiver` was loosened from `.len__comptime_0()` to `.len__comptime_`; a few lines of Rust plumbing in `crates/nikaia/src/check/host.rs` and `mod.rs` hand the asked copies to the other file's walk; no report file was written to `docs/briefs/bugs-2/` and no issue comment posted, since the agent instructions ask for a plain-words report and give no GitHub access
Found: a `pub` function with a `comptime` parameter cannot be called from another package: `pub fn rep(comptime n: i64, s: String) -> String { return f"{s}{n}" }` in `lib`, `println(lib::rep(3, "a"))` in the program gives `error[NK1343]: Internal compiler error.` `Rustc output: cannot find function `rep` in crate `lib`.`; cause unknown
Found: an array as a `comptime` parameter is an internal error, in one file too: `fn first(comptime xs: Array[i64, 3]) -> i64 { return xs[0] }` with `println(first([4, 5, 6]))` gives `error[NK1343]` `Rustc output: type `[i64; 3]` cannot be dereferenced.`; cause unknown
Found: an enum with a payload as a `comptime` parameter is an internal error, in one file too: `enum Mood { Calm, Loud(i64) }`, `fn tone(comptime m: Mood) -> i64 { return match m { Mood::Calm => 0, Mood::Loud(n) => n } }` with `println(tone(Mood::Loud(3)))` gives `error[NK1343]` `Rustc output: type `i64` cannot be dereferenced.`; cause unknown
Found: a `comptime` struct with a text field is refused when the struct stands in another file: `struct Pat { s: String }` and `impl Pat { fn size(self) -> i64 { return self.s.bytes.len() } }` in `w.nika`, `comptime P = Pat { s: "abc" }`, `let q = Pat { s: "abcd" }`, `println(f"{P.size()} {q.size()}")` in `main.nika` gives `error[NK1167]: `P.s` is a `String`, which a `comptime` can't hold.`, while the same program as one file prints `3 4`; cause unknown
Found: `a_types_rule_is_a_fact_of_a_value_read_as_a_field_of_another` is red with `--both-settings` on the compiler before this change too: `the settings differ (- at user-pool = 1, + at user-pool = default)`, standard error, `- warning: Type `Held` is more private than the item `of_parameter`.`; cause unknown
Needs: none
Changelog: A function or method with a `comptime` or `comptime?` parameter can be called from another file of its package
Issue: wrong I7: the suspected cause was only half of it, since a call in another file was not recognised as a `comptime` call at all (`comptime_params` was seeded from the file's own items only), so the calling file recorded no value copies to gather
Owner: none
Comment: none
Friction: the one compiler build took 25m 53s while the driver's checks used the same machine
Pushed: local 694839b94c959aa39332a8417c03eed72b1bd50c
Commit: A function with a `comptime` parameter is called from any file of its package (Fixes #4987)
Files: tests/compiler/tests/known/a_comptime_parameter_of_a_function_in_another_file.nika tests/compiler/tests/known/a_comptime_parameter_of_a_function_in_another_file.stdout crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/check_core_call_on.nika crates/nikaia-compiler/src/check_core_comptime.nika crates/nikaia-compiler/src/check_facts.nika crates/nikaia-compiler/src/check_host.nika crates/nikaia-compiler/src/check_program.nika crates/nikaia-compiler/src/check_walked.nika crates/nikaia-compiler/src/emit_core_args.nika crates/nikaia-compiler/src/emit_core_calls.nika crates/nikaia-compiler/src/emit_misc.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_call.rs crates/nikaia-compiler/src/lowered/check_core_call_on.rs crates/nikaia-compiler/src/lowered/check_core_comptime.rs crates/nikaia-compiler/src/lowered/check_host.rs crates/nikaia-compiler/src/lowered/check_program.rs crates/nikaia-compiler/src/lowered/check_walked.rs crates/nikaia-compiler/src/lowered/emit_core_args.rs crates/nikaia-compiler/src/lowered/emit_core_calls.rs crates/nikaia-compiler/src/lowered/emit_misc.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/check/host.rs crates/nikaia/src/check/mod.rs tests/compiler/tests/a_comptime_maybe_parameter_is_handed_on_inside_its_copy.stdout tests/compiler/tests/a_comptime_maybe_self_makes_a_copy_per_receiver.nika tests/compiler/tests/a_comptime_parameter_of_a_function_in_another_file.nika tests/compiler/tests/a_comptime_parameter_of_a_function_in_another_file.stdout tests/compiler/tests/a_method_comptime_parameter_is_bound_by_its_copy.stdout

> The issue is finished: a function with a `comptime` parameter can now be called from any file of its package. The issue's probe prints `a3`. Two local commits, nothing pushed: the known defect (80e91a6d56) and the fix, `Fixes #4987` (694839b94c).
> 
> **What works now**
> - Calls across files work for functions with `comptime` or `comptime?` parameters, and for methods with those or a `comptime? self`.
> - Chains work too: a copy in one file that calls a copy in a second, which calls a third.
> - After changing only the value in the calling file, the next run builds the new copy.
> - A value known only at run time is now refused at the call with NK1127, as it is within one file.
> 
> **The cause**
> - It was wider than the issue suspected. A call in another file was not recognised as a `comptime` call at all, so there was nothing to gather.
> - The call now finds the declaration in any file of the package. The declaring file asks the other files which copies they need.
> 
> **How I checked it**
> - The new test `a_comptime_parameter_of_a_function_in_another_file` failed on the unfixed compiler and passes now.
> - The other `comptime` tests, the field-function, shape-walk and regex tests pass. Clippy, the unproved check and pre-push (including its 1319 expectation tests) are green.
> - A second `lower-std` changed nothing.
> 
> **What to know when reviewing**
> - **Copy names:** a copy is now named by a digest of its values (`rep__comptime_951c…`), not a counter, because both files must arrive at the same name. Three existing tests pinned the old names. I re-recorded two and loosened the third's search text from `.len__comptime_0()` to `.len__comptime_`.
> - **Rust:** a few lines in `crates/nikaia/src/check/host.rs` and `mod.rs` only pass the requested copies through.
> 
> **Other defects I saw and left alone** (causes not looked into)
> - **Call from another package:** with `pub fn rep(comptime n: i64, s: String) -> String { … }` in `lib`, `lib::rep(3, "a")` gives NK1343, "cannot find function `rep` in crate `lib`".
> - **Array or enum with a payload as a `comptime` parameter:** both give NK1343 ("cannot be dereferenced"), even in one file:
>   - `fn first(comptime xs: Array[i64, 3]) -> i64 { return xs[0] }` called as `first([4, 5, 6])`
>   - `enum Mood { Calm, Loud(i64) }` with `fn tone(comptime m: Mood) -> i64 { return match m { Mood::Calm => 0, Mood::Loud(n) => n } }` called as `tone(Mood::Loud(3))`
> - **`comptime` struct with a text field, declared in another file:** this is refused with NK1167 but prints `3 4` as one file.
>   - `w.nika`: `struct Pat { s: String }` and `impl Pat { fn size(self) -> i64 { return self.s.bytes.len() } }`
>   - `main`: `comptime P = Pat { s: "abc" }`, `let q = Pat { s: "abcd" }`, `println(f"{P.size()} {q.size()}")`
> - **Test already red before my change:** `a_types_rule_is_a_fact_of_a_value_read_as_a_field_of_another` fails with `--both-settings` on the old compiler too. Its privacy warnings show up under only one of the two settings.
