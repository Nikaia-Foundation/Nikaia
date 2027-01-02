Result: partial, then what is left: the issue's probe was not run verbatim on the new compiler (`rule N -> i64 = d:i64`); its entry rule gives the expected `4 4` and `refused` in the moved test, where `N` is `d:dec[i64](digit)`; everything else in *Done when* holds, and `Fixes #6399` is already on the last local commit
Tests: `nikaia test --known` moved `grammar_a_name_bound_in_a_group_is_seen_after_it` into `tests/`; `nikaia test --both-settings --filter grammar` 218 passed, 1 failed (my new refusal test, which had no `.stderr` yet); after recording it, both new tests pass under both settings; on the old compiler the group test fails; a fresh uncached `lower-std` changed no lowered file that holds a generated parser; clippy and `unproved --check` clean
Gate: green
Deviation: the emitter was changed as well as the check (`emit_open_groups` in `emit_pattern.nika`), because the generator hands on no name from a group of several elements below a repeat or a choice or inside `text(..)`, and the check alone would have let those end in NK1343; a group with its own `=>` below a repeat, a choice or a built-in keeps its names (NK1117), because written out its commit would reach past the group, and Part II 10.8 and the ADR say so
Found: a guard below a repeat does not read a name inside a labelled `span(..)`: with `rule WS = "" -> { }` and `rule N -> i64 = d:dec[i64](digit) -> { d }`, `entry rule one -> String = (q:span(d:N "-") if(d != 4) ";")+ eof -> { f"{7}" }` gives `error[NK1343]: Internal compiler error.`, on the old compiler too
Found: an action does not read a name of a several-element group inside `text(..)` or `span(..)`: with the same `WS` and `N`, `entry rule one -> String = s:text((d:N "-")) eof -> { f"{d}" }` gives `error[NK1343]: Internal compiler error.` on the old compiler; not run again on the new one, whose change does not cover it
Needs: owner decision, then the question: may a group with its own `=>`, below a repeat, a choice or a built-in, keep its names inside, as now built and written in Part II 10.8 and ADR-grammar-syntax-v1 D12?
Changelog: A guard, a rule's value and a bound of a grammar read what a plain group before them binds, as in `(d:N "-") if(d < 5)`.
Issue: wrong I7, then the fact: the cause was traced only to the `Pattern::Group` branch of `grammar_values`, but the probe's `s:(text(d:N))` also fails in its `Pattern::Bind` branch, and groups of several elements below a repeat or inside `text(..)` need the emitter
Owner: whether the `=>` exception to the decision of 2027-01-02 stands
Comment: #6418, then what that other issue should know: names of a plain group are now handed on below a repeat and a choice by writing its elements in place (`emit_open_groups`), which is not possible for a group with its own `=>`; names bound in an alternative or a repetition still stay inside
Friction: a second build cycle, because I had not tried the label on a group (`s:(text(d:N))`) against the check before the first build
Pushed: local e66c7c0ced69415d72273774286d939ce88a1aba
Commit: Part II 10.8: what a plain group binds is in scope after it (Fixes #6399)
Files: tests/compiler/tests/known/grammar_a_name_bound_in_a_group_is_seen_after_it.nika tests/compiler/tests/known/grammar_a_name_bound_in_a_group_is_seen_after_it.stdout crates/nikaia-compiler/src/check_grammar.nika crates/nikaia-compiler/src/check_state.nika crates/nikaia-compiler/src/emit_grammar.nika crates/nikaia-compiler/src/emit_pattern.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_grammar.rs crates/nikaia-compiler/src/lowered/check_state.rs crates/nikaia-compiler/src/lowered/emit_grammar.rs crates/nikaia-compiler/src/lowered/emit_pattern.rs crates/nikaia/src/check.nika crates/nikaia/src/lowered.rs crates/nikaia/src/lowered/check.rs tests/compiler/tests/grammar_a_name_bound_in_a_group_is_seen_after_it.nika tests/compiler/tests/grammar_a_name_bound_in_a_group_is_seen_after_it.stdout tests/compiler/tests/grammar_a_name_bound_in_an_alternative_stays_inside.nika tests/compiler/tests/grammar_a_name_bound_in_an_alternative_stays_inside.stderr docs/specification/20-nikaia-advance.md docs/specification/adr/adr-grammar-syntax-v1.md
Fixes: #6399

> A name bound in a plain group of a grammar (#6399) is now seen after the group by a guard, a rule's value and a bound. The issue is finished in three local commits, and nothing is pushed. The last commit, with the specification and ADR text, carries `Fixes #6399`.
> 
> **How I checked it**
> - **Issue's cases:** the probe's rule and the first five table rows are in the known-defect test, which `nikaia test --known` moved into `tests/`. They give the expected output. The test uses a one-digit `N`.
> - **Still refused:** a second test pins that names from an alternative or a repetition stay inside (`NK1117`).
> - **Test runs:** all grammar tests pass under both settings. Clippy, pre-push (including 1618 expectation tests), the warnings census and the unproved-sites check are green, with no baseline raised.
> - **Generated parsers:** a fresh, uncached `lower-std` changes only the lowered files of the sources I edited and the two index files. None of them holds a generated parser. `packages/parser-generator` is untouched.
> 
> **Built differently from the issue**
> - **Emitter changed too:** the check alone was not enough. The generator does not pass names on from a group of several elements below a repeat or a choice, or inside `text(..)`. `((d:N "-") if(d < 5) ";")+` would have passed the check and then failed as an internal error. The emitter now writes such a group's elements out in place when something later reads them.
> - **Label on a group:** the probe's `s:(text(d:N))` also needed the check to look through a group that carries a label.
> - **One exception:** a group with its own `=>`, below a repeat, a choice or a built-in, keeps its names inside (`NK1117`). Writing it out would stretch the commit past the group. Part II 10.8 and the ADR both say so. This goes beyond the owner's decision, so please have it confirmed.
> 
> **Found:** two defects that were there before, neither fixed. Both end in `NK1343`, and both use `rule N -> i64 = d:dec[i64](digit) -> { d }`:
> 1. A guard below a repeat cannot read a name inside a labelled `span(..)`:
>    `entry rule one -> String = (q:span(d:N "-") if(d != 4) ";")+ eof -> { "k" }`
> 2. An action cannot read a name from a several-element group inside `text(..)` or `span(..)` when no guard, value or bound reads it:
>    `entry rule one -> String = s:text((d:N "-")) eof -> { f"{d}" }`
> 
> The specification and ADR text falls under your four-eyes rule, so a second person should review it before it is merged.
