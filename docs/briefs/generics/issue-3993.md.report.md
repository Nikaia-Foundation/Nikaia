Result: done
Files: crates/nikaia-compiler/src/declared.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/declared.rs tests/compiler/nikaia.contracts tests/compiler/tests/a_package_generic_method_binds_its_type_from_the_receiver.nika tests/compiler/tests/a_package_generic_method_binds_its_type_from_the_receiver.stdout tests/compiler/tests/known/a_package_generic_method_binds_its_type_from_the_receiver.nika tests/compiler/tests/known/a_package_generic_method_binds_its_type_from_the_receiver.stdout
Commit: A generic type's method receiver carries its type arguments, so another package binds T from it
Body: declared_function (declared.nika) gave every method's self the bare owner type (`StoreShelf`, no args), so the ledger wrote `ref mut self` and a dependent's receiver_bindings (check_calls.nika) bound no T, while struct_parameters (check_collect.nika) holds only this package's types: `s.put("a")` on a dependency's StoreShelf[String] passed `&'static str` where rustc wanted String (NK1343). Now self is the impl's target as written (`StoreShelf[$T]`) when it has arguments, the std.contracts convention (`self: ref Vec[T]`); the ledger writes `mut self: ref StoreShelf[T]`. Traced, the issue's suspected cause held. The test, committed first as known, failed before with NK1343 mismatched types, prints 2 now. Two unrelated fmt hunks of declared.nika ride along (a format-only commit would need its own lower-std round).
Fixes: #3993
Tests: known test failed on HEAD binary (NK1343), passes after and `nikaia test --known` moved it; --both-settings 2 passed; filters generic/impl/trait/shelf/stack 34+27+43+2+12 passed; lower-std fixpoint stable; clippy nikaia-compiler clean; pre-push green (expectations 921)
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A method called directly on another package's generic type binds the type's parameters from the receiver; the ledger writes such a receiver typed, `self: ref Shelf[T]`.
Issue: complete
Friction: none
Disk freed: none (project-tests cache 942M, / 48G free, no new entry over 100 MB)
Reviewed: 0a45fee459104e7b55329b70e5a5a6a2abf8d229f832bfb3e223b5fa99180fac
Pushed: local 159e8c933e89a1c1d75d953a2b74b96935ee27d7
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01JCXBR6RDY3EtrD4ZRK99tJ
