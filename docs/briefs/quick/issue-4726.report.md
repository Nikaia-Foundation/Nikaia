Result: done
Tests: the 2 tests the issue names and `a_text_literal_beside_text_of_its_own_inside_a_type` fail on the old binary and pass with `--both-settings` on the new one; 2185 `tests/compiler` programs picked by filter (literal, text, generic, bound, list and others) pass under the default setting, 3 of them taken from their last run; full suite not run
Gate: green
Deviation: the known-defect file to move is not in the repository, so the test was written new; its program says `keep item` in the trait and the `impl`, because NK1264 now refuses the issue's version; the fix also covers type variables fixed by a `Vec[T]`, `T?`, map or receiver without any bound, because they had the same cause; a third test covers those
Found: `pick(["a"], one)` for `fn pick[T: Clone](xs: Vec[T], other: T) -> T` with `one` a `String` a call made: NK1343 "Expected reference `&&str` found reference `&nikaia_std::block::Text`"; the same with a name bound to a literal list, and NK1343 "mismatched types" with both parameters `keep`
Found: `g(one, "x")` for `fn g[T: Clone](o: T?, b: T) -> T` with `one` a `String`: NK1343 "Expected reference `&nikaia_std::block::Text` found reference `&&'static str`"
Found: `g((one, 1), "x")` for `fn g[T: Clone](t: (T, i64), b: T) -> T`: NK1343 "Expected reference `&nikaia_std::block::Text` found reference `&&'static str`"; `bind` in `ty.nika` has no `Ty::Tuple` case, which is the suspected cause
Found: `pick(own, one.trim())` with `own: Vec[String]`: NK1343 "Expected reference `&nikaia_std::block::Text` found reference `&&str`"; the same in `fn f(v: Vec[String], s: String) -> String { return pick(v, s) }`; a refusal asking for a copy seems right
Found: `let r = lastone(own, "x")` then `println(r)` for `fn lastone[T](xs: Vec[T], o: T) -> ref T from o { return o }`: NK1343 "temporary value dropped while borrowed"; it was NK1343 "mismatched types" before this commit, and `f"x{own.len()}"` in its place works
Needs: none
Changelog: A text literal, or a list of them, handed to a generic function whose type variable is `String` through a trait bound, another argument or the receiver now builds instead of ending in an internal compiler error (#4726).
Issue: rules-gap, I did not look up the I-numbers in docs/issues.md; the facts: the known-defect file it names does not exist, its probe is stopped by NK1264 before it reaches the defect, and it says a generic function without a trait bound works, which holds only beside lists made of literals alone
Owner: none
Comment: none
Friction: two extra lowering or build rounds for my own mistakes in `text_tiers.nika` (a function name already taken, a `ref` walk handed to a `mut` parameter, a value read after its move), and a `warnings.nika` run together with `lower-std` that passed the 10-minute limit
Pushed: local e85a2ca5d41dadc195d97ba1f6a0b80c9f1bd43f
Commit: A text literal at a type variable that is String elsewhere is text of its own (Fixes #4726)
Files: crates/nikaia-compiler/src/check_arguments.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arguments.rs crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/text_tiers.nika tests/compiler/tests/a_list_of_text_literals_for_a_type_read_off_a_trait_bound.nika tests/compiler/tests/a_list_of_text_literals_for_a_type_read_off_a_trait_bound.stdout tests/compiler/tests/a_text_literal_beside_text_of_its_own_inside_a_type.nika tests/compiler/tests/a_text_literal_beside_text_of_its_own_inside_a_type.stdout tests/compiler/tests/a_text_literal_for_a_type_read_off_a_trait_bound.nika tests/compiler/tests/a_text_literal_for_a_type_read_off_a_trait_bound.stdout

> "A text literal handed to a parameter whose type is read off a trait bound" (#4726) is finished. It is one local commit with `Fixes #4726`, not pushed.
> 
> **What works now**
> - The issue's program builds and prints `a`.
> - A list of literals works too, handed over directly or through a name, with or without its type written.
> 
> **Cause:** it was wider than the issue suspected, and a trait bound is not needed. The call failed whenever the type variable was `String` only inside another argument's type:
> - a `Vec[T]`, for example `pick(own, "x")` with `own: Vec[String]`; the issue lists this shape as working, but it only did beside lists made of literals alone
> - a `T?` or a map
> - a bound's `impl`
> - the receiver of a method
> 
> I fixed all of these in the checker (`check_arguments.nika`). Names, fields and call results that hold only literals are handled in `text_tiers.nika`.
> 
> **How I checked it**
> - The two tests the issue names, plus `a_text_literal_beside_text_of_its_own_inside_a_type`, fail on the old compiler and pass under both settings on the new one.
> - 2185 related programs in `tests/compiler` pass.
> - Clippy, the unproved check and pre-push are green.
> 
> **Different from the issue**
> - The known-defect file it wants moved is not in the repository, so I wrote the test new.
> - Its program is now refused with NK1264, so the test says `keep item` in the trait and the `impl`.
> 
> **Still broken** (all were NK1343 before too; `own: Vec[String]`, and `one` is a `String` made by a call):
> ```nika
> pick(["a"], one)              // literal list beside a bare String; also a name bound to such a list,
>                               // and with both parameters `keep`
> g(one, "x")                   // fn g[T: Clone](o: T?, b: T) -> T
> g((one, 1), "x")              // fn g[T: Clone](t: (T, i64), b: T) -> T; `bind` in ty.nika has no tuple case
> pick(own, one.trim())         // a view where T is String: should probably be a refusal asking for a copy
> fn f(v: Vec[String], s: String) -> String { return pick(v, s) }   // same, with a lent parameter
> let r = lastone(own, "x")     // fn lastone[T](xs: Vec[T], o: T) -> ref T from o
> println(r)                    // the built text is dropped too early; f"x" in its place works
> ```
> The last one now fails with a different rustc message. The pass that keeps temporaries alive runs before the checker and takes every literal for static text.
> 
> I tried only functions of the program itself. The checker's new rule leaves out generic functions of other packages, so those may still fail.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
