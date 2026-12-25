Result: done
Body: three commits: the known defect; the fix (`reachable` in check_access.nika asks the package's files whether the name is a grammar; a private method's help, `pub fn Count::of`, had the same fault and now says `pub fn of` in the `impl` of `Count`); and a defect met beside it: a private generic called with types in brackets (`lib::Priv::read[i64](..)`, `lib::first[i64, i64](..)`) drew NK1117 "`i64` isn't declared anywhere" and is NK1110 now (`check_core_call_filled`). No Rust added.
Fixes: #5124
Pushed: local a6f790961f5ef970db0239c17467bde38e0341cf
Tests: known defect a_private_grammar_of_a_package_is_offered_by_pub_grammar failed on HEAD, moved by `nikaia test --known`; a_private_generic_of_a_package_called_with_types_is_refused_as_private gave NK1117 before its fix; tests/compiler filters private (15), _of_another_package (7), dsl_block (6), package (59) green; clippy, fmt, lower-std, pre-push (expectations 1114) green
Gate: green
Deviation: none
Found: a package's own test cannot call an entry that takes types of its private grammar, against ADR-403 D1 (a package's own tests see its private names). Probe: package `lib` with src/main.nika `grammar Priv { entry rule read[T] -> T = d:dec[T](digit+) -> { d } }` and tests/typed.nika `use lib` / `fn main() throws { let n: i64 = lib::Priv::read[i64]("2") println(f"{n}") }` (one statement per line), `nikaia test` in lib: error[NK1110] "You can't use `Priv::read` from here: it's private to `lib`." (NK1117 before this run); expected: it prints 2, as `lib::Priv::n("2")` of an entry without types does there. Suspected: `grammar_types_beside` in grammar_types.nika puts the entry in `hidden`, so no copy is made for the test program (check: treat it as offered where the calling package is the library's own tests)
Found: a `pub` function of another package with two type parameters cannot be called with its types in brackets, against ADR-type-kinds-v1 D9 (a call may name a function's type arguments, warned with NK1233). Probe: package `lib` with `pub fn twop[A, B](a: A, b: B) -> A { return a }`, consumer with `lib = { path = "../lib" }`: `use lib` / `fn main() throws { println(f"{lib::twop[i64, i64](2, 3)}") }`, `nikaia check src/main.nika` in the consumer: error[NK1117] "`i64` isn't declared anywhere."; expected: warning NK1233 and it builds, as `lib::id[i64](2)` of a one-parameter function draws NK1233. Traced: `check_core_call_filled` in check_core_call.nika returns null where `parameters.len() != 1` for a path, since the ledger does not keep the order the type parameters were written in
Needs: none
Changelog: NK1110's help names what makes the item public: `pub grammar Priv` for an entry of a private grammar, `pub fn of` in the `impl` of `Count` for a private method, instead of `pub fn Priv::n`, which nobody can write. A private generic of another package called with its types in brackets is refused as private too, not with "`i64` isn't declared anywhere".
Issue: complete
Friction: none
Disk freed: none (nikaia-project-tests 8.9G, 20G free on /; new entries over 100 MB: rlib/e0a26771 408 MB, rust-library-user/08f90444 675 MB)
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx1WsxcgRCme3g4Utf
