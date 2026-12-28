Result: done
Tests: `nikaia test --both-settings` on 11 touched programs, 11 passed; the new `a_type_only_the_brackets_say_is_asked_for_there` failed on the unfixed compiler as a known defect and passes now; `it` tests typecheck, lambdas, specification, run_names_the_file, 140 passed; the second `lower-std` changed no further file; full suite not run
Gate: green
Deviation: the list's element type still does not reach the call; I judged the refusal by design (Part I 4.6, ADR-type-kinds-v1 D9) and fixed NK1245's help instead, which advised `let x: T = …`, refused with the same error; also added a passing test that the bracket form works in a list
Found: a call that hands on the caller's own type parameter is refused though its brackets say the type: `fn one[T]() -> T { panic("x") }` and `fn first[T]() -> T { return one[T]() }` give "error[NK1245]: The compiler can't tell what type `one[T]()` is."
Found: a method named `of` skips the NK1245 check (suspected: `a_standing_member` in check_arith.nika): `struct S { k: i64 }`, `impl S { fn of[T](self) -> T { panic("x") } }`, in `main` `let s = S { k: 1 }` and `let a = s.of()` give "error[NK1343]: Internal compiler error." with "Rustc output: type annotations needed."; the same method named `pick`, called as `let a: A = s.pick()`, is refused with NK1245
Found: NK1245 on a generic method's call still gives help that does not work: `let a: A = s.pick()` over `fn pick[T](self) -> T` says "Write the type down where the value is made, such as `let x: T = …`", while `s.pick[A]()` is accepted
Needs: supervisor decision, whether the declared type of a place should fill a type parameter that only the result names (`let p: Point = make()`); no ADR I found rejects it explicitly, and a result of `Vec[T]` or `T?` is already accepted with only the place saying the type; if yes, `Fixes #5945` should come off before the push
Supervisor: accepted; the refusal stands (Part I 4.6: a type parameter is filled from the arguments, and the brackets are the place where only they can say it, `json::read[Contact](bytes)`, ADR-grammar-typed-read-v2 D11). No inference from the place; `Fixes #5945` stays.
Changelog: Where only a call's brackets can say its type, as for `make()` of `fn make[T]() -> T`, NK1245 now says to write `make[MyType](…)` instead of a type on the `let`, which did not help.
Issue: broke I5, the Found gives no declaration of `make`, so the probe had to be guessed (I took `fn make[T]() -> T`, which gives its exact message)
Owner: none
Comment: none
Friction: guessing what `make` was, since the issue holds no full probe, took most of the probing before the first edit
Pushed: local 0fb45dafe5bf31be2601a644fe502a206e5084e2
Commit: NK1245 on a call whose type only its brackets can say asks for the brackets (Fixes #5945)
Files: tests/compiler/tests/known/a_type_only_the_brackets_say_is_asked_for_there.nika tests/compiler/tests/known/a_type_only_the_brackets_say_is_asked_for_there.stderr crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_core_call.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_core_call.rs tests/compiler/tests/a_call_typed_by_its_brackets_stands_in_a_list.nika tests/compiler/tests/a_call_typed_by_its_brackets_stands_in_a_list.stderr tests/compiler/tests/a_call_typed_by_its_brackets_stands_in_a_list.stdout tests/compiler/tests/a_type_only_the_brackets_say_is_asked_for_there.nika tests/compiler/tests/a_type_only_the_brackets_say_is_asked_for_there.stderr

> `let h: Vec[A] = [make()]` with `fn make[T]() -> T` is still refused with NK1245. I concluded the refusal is by design, so what I fixed is the misleading help. The fix is committed locally as "NK1245 on a call whose type only its brackets can say asks for the brackets (Fixes #5945)".
> 
> **Why it stays refused**
> - The list is not special: `let x: A = make()` was refused too.
> - Part I 4.6 fills a type parameter from the arguments, or from the call's brackets when nothing else says it (also ADR-type-kinds-v1 D9). The place the call stands in is not a source.
> - An existing test, `grammar_typed_entry_through_a_function`, already pins the same refusal for `let n: i64 = lib::read("4")`.
> - The issue didn't give `make`'s declaration. I took it to be `fn make[T]() -> T`, which gives exactly the message in the Found.
> 
> **What works now**
> - The help used to say `let x: T = …`, which got the same error again. It now says ``Write the type in brackets: `make[MyType](…)` ``, and the note says which type parameter nothing tells.
> - This covers plain functions, functions with several type parameters, and a type's own function such as `Shelf::first()`.
> 
> **How I checked it**
> - The known-defect test was committed first, failed on the old compiler, and `nikaia test --known` moved it into `tests/`.
> - A second new test shows that the bracket form runs inside a list.
> - The tests the change touches (both settings), the related `it` tests, clippy and pre-push (1393 expectation tests) are green.
> 
> **For you to decide:** if a declared type should fill `T` (`let p: Point = make()`), that is a language extension and needs its own decision. No ADR I found explicitly rejects it. It is also uneven today: a function returning `Vec[T]` or `T?` is already accepted with only the place saying the type. If you want that extension, take back the `Fixes` before the push.
> 
> **Also broken, not fixed**
> 1. Handing on the caller's own type parameter is refused with NK1245, although the brackets say the type:
>    ```nika
>    fn one[T]() -> T { panic("x") }
>    fn first[T]() -> T { return one[T]() }
>    ```
> 2. A method named `of` skips the NK1245 check, so this ends in NK1343 (internal compiler error). The same method named `pick` is refused properly. The likely cause is `a_standing_member` in `check_arith.nika`, which exempts any method called `of`.
>    ```nika
>    struct S { k: i64 }
>    impl S { fn of[T](self) -> T { panic("x") } }
>    fn main() throws {
>        let s = S { k: 1 }
>        let a = s.of()
>    }
>    ```
> 3. For a method call such as `let a: A = s.pick()`, NK1245 still gives the old help, though `s.pick[A]()` works. D9 leaves the bracket form for methods undecided, so I did not recommend it there.
