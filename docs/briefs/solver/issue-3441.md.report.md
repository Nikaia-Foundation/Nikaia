Result: done
Files: crates/nikaia-std/src/compiler/bounds_derived.nika crates/nikaia-std/src/compiler/bounds_walk.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/bounds_derived.rs crates/nikaia-std/src/compiler/lowered/bounds_walk.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/a_read_of_an_element_its_callers_compare_is_derived.nika tests/compiler/tests/a_read_of_an_element_its_callers_compare_is_derived.stdout tests/compiler/tests/a_read_of_an_element_its_callers_compare_is_derived.bounds
Commit: bounds: a derived precondition may claim a read of an element its callers compare (ADR-prover-array-terms-v1 D7)
Body: DerivedClaim gets `at` (the index parameter: the claim is of `left[at]`) and `flipped` (`right <= left`). derived_guards (bounds_derived.nika) collects, in every body, each comparison of a read `X[t]` (X a path, t a name or literal) with a whole number, a path or a path's length, and puts it with each call in that body that hands `t` and `X` (or whose receiver holds X); derived_read_claims puts in the callee's parameters where the index is a whole-number parameter not `mut` and not bound again, and the list a parameter (or path from one) or a method's `self.f`; at most 4 per function (most_read_claims). `==` gives two claims (`X[v] <= c`, `c <= X[v]`), `!=` one `apart` against a number. At a call bounding_derived_read (bounds_walk.nika) states the read as the caller's element name `xs[v]` (or the read `xs[][t]` of its term); at the callee's entry bounding_derived_entry states it of the element name `self.ys[v]`, so a write in the callee drops it by D2. Each claim is still an obligation at every site (D11). The issue's probe: `a[k + 1]` was `checked: a value read out of a list, of which the walk knows no fact`, now proved, with `derived ins: ..., self.ys[v] <= -1, -1 <= self.ys[v]`; the free-function form proves `a[k + 1]` and `k + 1` too.
Fixes: #3441
Tests: new tests/compiler/tests/a_read_of_an_element_its_callers_compare_is_derived (method form, free form, and a callee one caller does not guard, which keeps its check) blessed and green --both-settings; on $NIKAIA_OLD (5cda19f37) its lines 14 and 28 `a[k + 1]` (and 28 `k + 1`) are checked, so the .bounds fails there; `check --bounds` of the 103 tests with derived rows, old vs new binary: only the new test differs; lower-std fixpoint stable (second build, lowered unchanged); nikaia fmt no change; cargo fmt, clippy, pre-push below
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A private function's derived precondition may claim a read of an element that every caller compares, `self.place[v] == -1`, so the callee proves what follows from it (ADR-prover-array-terms-v1 D7)
Issue: complete
Comment: #3386 ADR-prover-array-terms-v1 D7 is built (#3441): a callee such as heap_insert now gets its callers' guard on an element (`self.place[v] < 0`) as a derived precondition, from comparisons with a whole number, a length or another argument.
Friction: none
Disk freed: none (target/nikaia-project-tests 2.0G, disk 33G free, no new entry over 100 MB)
Reviewed: 49c1370d5a3949acab4e5af0ab39e3f66dafb94981e6594ee677e2e7a117bc5d
Pushed: local 5a07dffc122bcd0537b95390d53ee0fddd577224
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
