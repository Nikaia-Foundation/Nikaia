Result: done
Tests: the three `a_tuple_assignment*` programs pass with both settings (list read behind `(i, b) = pick(2)` stops with exit 101); the refusal test fails on the unfixed compiler, but on a parse error at `_`, not on its later cases; about 60 programs whose `.stderr` holds NK1191, NK1283 or NK2105 passed before the last merge of `develop`, six of them run again after it; 143 Rust tests (tuple_let, list_operators, type_rules, typecheck, specification, sysroot::the_committed) pass on the final state; `nikaia check scripts/perfgate.nika` says Checked; clippy clean
Gate: green (the run before it was red in `expectations` on one program, `a_stream_grammar_reads_bytes_that_are_not_utf8`, which passed twice alone and in the repeated gate without a change)
Deviation: the grammar rules were also written in Rust in `crates/nikaia/src/parser/mod.rs`, because that parser is the one in use (for #557 / #125); `check_types.nika`, `check_arith.nika`, `check_binds.nika` and `check_core_ops.nika` changed beyond the files the issue names, because the refusals are decided there; `t + t`, `-t` and `let (a, b) = 5` got proper refusals along the way
Found: `(x, b) = (300, "z")` with `x: u8`, and `let (t, u) = (300, "z")` followed by `x = t`, give NK1343, while `let t = 300` followed by `x = t` gives NK1116
Found: `t <<= 1` and `t &= 1` with `t` a list or a tuple give NK1343
Found: `"a" + (1, 2)`, and `s += (1, 2)` with `s` a text, give NK1343
Found: `let (a, b) = [1, 2]` and `let (a, b) = null` give NK1343
Found: `(a, b) = (1, null)` gives NK1105 that shows the type as `??`
Found: `(_, _) = (1, 2, 3)` is refused with NK1283, but the message calls it "A `let`" (a gap of my own change, left open)
Found: a program can itself write the compiler's internal names `__spread0` and `__nikaia_arg0`
Found: `nikaia fmt` rewrites untouched code in `check_types.nika` and `check_core_ops.nika`, and `nikaia fmt --check scripts/perfgate.nika` is not clean
Found: `a_stream_grammar_reads_bytes_that_are_not_utf8` failed once in the gate, cause unknown: "error while loading shared libraries: libnikaia_run_plain_bundle_d2b397d24a2a7513.so: cannot open shared object file: No such file or directory"
Found: `sysroot::the_committed_rust_is_what_this_compiler_lowers` and `sysroot::the_tools_lower_the_same_on_one_thread_as_on_every_core` failed in one long `it` run, reporting drift in about 20 lowered files that were not mine; the second passed alone, the first later in a smaller run; cause unknown
Needs: none
Changelog: `(a, b) = v` assigns each part of a tuple to a name, a field, an element or `_`, an index assigned this way is checked like any other, and a left side that cannot be assigned to is refused with a clear message (`NK1432`).
Issue: rules-gap, the files under *Limits* left out the Rust parser in use (`crates/nikaia/src/parser/mod.rs`) and the four checker files where NK1191 and NK1283 are decided (I did not look up which rule of docs/issues.md covers this)
Owner: none
Comment: #557, the tuple assignment added grammar rules to the Rust parser `crates/nikaia/src/parser/mod.rs` that mirror `parser_grammar.nika` and go when that parser goes
Friction: the interruption, after which the lowered files stood at `HEAD` again on a newly merged `develop`, so lowering, build and all checks ran a second time; before that, a full disk that aborted a long test run
Pushed: local 91d83e36955d886b932466639edb5c785cb9b0b0
Commit: What does not fit a tuple assignment is refused where it stands (#5642)
Files: tests/compiler/tests/known/a_tuple_assignment_is_seen_by_the_prover.nika tests/compiler/tests/known/a_tuple_assignment_is_seen_by_the_prover.stdout crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/node_numbers.rs crates/nikaia-compiler/src/lowered/parser_grammar.rs crates/nikaia-compiler/src/lowered/tuple_assign.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-compiler/src/node_numbers.nika crates/nikaia-compiler/src/parser_grammar.nika crates/nikaia-compiler/src/tuple_assign.nika crates/nikaia/src/parser/mod.rs tests/compiler/tests/a_tuple_assignment.nika tests/compiler/tests/a_tuple_assignment.stdout tests/compiler/tests/a_tuple_assignment_is_seen_by_the_prover.nika tests/compiler/tests/a_tuple_assignment_is_seen_by_the_prover.stdout crates/nikaia-compiler/src/check_arith.nika crates/nikaia-compiler/src/check_binds.nika crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/check_types.nika crates/nikaia-compiler/src/lowered/check_arith.rs crates/nikaia-compiler/src/lowered/check_binds.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs crates/nikaia-compiler/src/lowered/check_types.rs docs/specification/30-nikaia-tooling.md docs/specification/adr/README.md tests/compiler/tests/a_tuple_assignment_that_does_not_fit_is_refused.nika tests/compiler/tests/a_tuple_assignment_that_does_not_fit_is_refused.stderr
Fixes: #5642, #5613

> **"An index assigned through a tuple reads past the end of a list unchecked" (#5642) is finished**, in three local commits that I haven't pushed: `3cb78fad`, `24a4a5cb` and `91d83e36`. The last one carries `Fixes #5642` and `Fixes #5613`.
> 
> ## What works now
> - **The defect is gone:** after `(i, b) = pick(2)`, reading a list at `i` is checked, and the probe stops with exit code 101 and the message.
> - **The form:** `(a, b) = v` evaluates the right side first, then assigns from left to right. A position can be a name, field, element, `_` or a nested tuple.
> - **The refusals:**
> 
> | Case | Code |
> |---|---|
> | a position that isn't `mut` | `NK1139` |
> | wrong number of parts | `NK1283` |
> | `(a, b) += …`, or `t += …` with `t` a tuple | `NK1191` |
> | `3 = a`, `two() = 5`, `(a, 3) = two()` | `NK1432` (new) |
> 
> - **Specification:** the `NK1191`, `NK1283` and `NK1432` rows are in the Part III table, and the ADR is marked as built.
> 
> ## How I checked it
> - **Tests:** the three `a_tuple_assignment*` tests pass with both settings. No program in the refusal test gives `NK1343`.
> - **Unfixed compiler:** it fails the refusal test, but on a parse error at `_`, so it never reaches the later cases.
> - **Other checks:** `scripts/perfgate.nika` still checks. The 143 related Rust tests, clippy and pre-push are green on the current `HEAD`.
> 
> ## Built otherwise than the issue says
> - **Rust:** the grammar rule is also in `crates/nikaia/src/parser/mod.rs`, because that parser is the one in use. This counts for #557 and #125.
> - **More files:** the refusals also needed `check_types`, `check_arith`, `check_binds` and `check_core_ops`.
> - **Fixed along the way:** `t + t` and `-t` on tuples are now `NK1191`, and `let (a, b) = 5` is `NK1283`. `NK2105` no longer shows internal names.
> 
> ## Left over
> `(_, _) = (1, 2, 3)` is refused correctly, but the message calls it "A `let`".
> 
> ## Other things I saw broken
> - **These give `NK1343`** instead of a proper message:
>   - `(x, b) = (300, "z")` with `x: u8`; also `let (t, u) = (300, "z")` followed by `x = t`
>   - `t <<= 1` and `t &= 1` on a list or tuple
>   - `"a" + (1, 2)`, and `s += (1, 2)` with `s` a text
>   - `let (a, b) = [1, 2]` and `let (a, b) = null`
> - **Unclear type:** `(a, b) = (1, null)` gives `NK1105` with the type shown as `??`.
> - **Reserved names:** a program can use the compiler's internal names `__spread0` and `__nikaia_arg0`.
> - **Formatting:** `nikaia fmt` rewrites code I didn't touch in `check_types.nika` and `check_core_ops.nika`, and `scripts/perfgate.nika` isn't clean either. I took its changes to other code out of my commit.
> - **Failures that didn't repeat**, causes unknown:
>   - `a_stream_grammar_reads_bytes_that_are_not_utf8` failed once in pre-push because a shared library was missing (`libnikaia_run_plain_bundle_….so`). It then passed alone and in the next pre-push.
>   - `sysroot::the_committed_rust_is_what_this_compiler_lowers` and `sysroot::the_tools_lower_the_same_on_one_thread_as_on_every_core` failed in one long run of the Rust tests. The first has since passed in a smaller run and the second alone.
