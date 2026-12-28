Result: done
Tests: the issue's probe on `target/fast/nikaia` and `$NIKAIA_OLD` prints `z` and `none`, on the older binaries 4dd836d5bc8f and e81632797c0b it is refused with NK1180 at field `x`; `nikaia test --both-settings --project tests/compiler --filter the_fields_of_an_inner_fields_type` 2 passed, 0 failed; the same two tests on 4dd836d5bc8f (before the fix) 0 passed, 2 failed
Gate: green
Deviation: no compiler change and no known defect under `tests/known/`, because the probe already passes on `develop` (fixed by 0145ecee4e, the fix for #5826); two tests in `tests/compiler/tests/` pin it instead, as the issue allows; cargo fmt, clippy and `lower-std` were not run by hand, since no Rust and no compiler source changed
Found: none
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: none
Pushed: local 3f1e4bbd7776ba3a69fe9b4a2bfd7e46e52555a3
Commit: Tests: `q.ty::fields` in a walk over the fields of a field's own type (Fixes #5825)
Files: tests/compiler/tests/the_fields_of_an_inner_fields_type_are_walked.nika tests/compiler/tests/the_fields_of_an_inner_fields_type_are_walked.stdout tests/compiler/tests/the_fields_of_an_inner_fields_type_that_is_no_struct_are_refused.nika tests/compiler/tests/the_fields_of_an_inner_fields_type_that_is_no_struct_are_refused.stderr

> The false refusal over `q.ty::fields` (#5825) was already fixed on `develop`, so I changed no compiler code. I added two tests that pin the behaviour and committed them locally with `Fixes #5825`.
> 
> **What fixed it:** the commit "A loop inside a walk stands at its own field: `q.default` of an inner walk is the inner field's" (`0145ecee4e`, for #5826). Before it, `q` in the inner loop was read as the outer field, so the outer `x: i64` triggered the refusal.
> 
> - **Before:** two older binaries refuse the issue's probe with exactly the reported `NK1180` at field `x`. One of them already had the fix for #5802, so that fix alone did not cover this case.
> - **Now:** the same probe prints `z` and `none`.
> 
> **The tests**, in `tests/compiler/tests/`:
> - **`the_fields_of_an_inner_fields_type_are_walked`** covers:
>   - arms written `Struct(s)` and `Struct(_)`;
>   - several struct and non-struct fields in the outer struct;
>   - a `match` on the inner field's kind;
>   - one level deeper.
> - **`the_fields_of_an_inner_fields_type_that_is_no_struct_are_refused`** pins the refusal that should stay. If the inner struct itself has a non-struct field, `NK1180` still comes, and it now names that inner field (`In`, at `k`).
> 
> Both tests pass under `--both-settings` and fail on the binary from just before the #5826 commit. The pre-push checks that apply to these files are green.
> 
> Because the probe already passed, I put the tests straight into `tests/` instead of going through `tests/known/`, as the issue allows. Nothing is left to do.
Supervisor: 2026-12-27: auto-accepted (Result/Deviation as written)
