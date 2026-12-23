Result: done
Files: crates/nikaia-compiler/src/proofs_answers.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/proofs_answers.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia-std/src/runtime/nikaia.proofs crates/nikaia/src/nikaia.proofs docs/specification/adr/adr-prover-loops-v1.md packages/logic/nikaia.proofs tests/compiler/nikaia.proofs tests/compiler/tests/a_warm_build_searches_an_edited_book_entry_again.nika tests/compiler/tests/a_warm_build_searches_an_edited_book_entry_again.stdout
Commit: A build writes back the proof it searched for an entry that does not check
Body: Two causes. (1) A parallel walk's worker searched the bent entry again, but `proofs_book_found` and `proofs_book_merge` dropped its answer wherever the book held any entry under that key. (2) A kept walk (user cache, `walks/`) was taken wherever entries merely existed, so one made under `--locked` on a bent book was taken later and wrote a poorer book; its record now holds a digest of the entries it read (`r 3`; `r 2` records are walked again once) and names an entry that did not check as missing. The books in this commit are what lower-std and the tests now write: mostly `unknown` of older solvers renewed, lost before by (1); packages/logic also has 4 certificates replaced. A first commit repairs four tests that were red at HEAD.
Fixes: #4665
Tests: new test ok in both settings, and FAILED on the unfixed compiler (14 bent lines left, --locked 1). By hand on an 18-entry book: all bent or each alone, warm: the first book again, --locked passes. 135 test programs named proof/book/locked/trace/walk ran: 4 failed, the same 4 on the unfixed compiler, repaired in the first commit and ok in both settings. Unit tests: `nikaia --lib proofs:: bounds::` 5 passed (nikaia-compiler has none named proofs); clippy, fmt, lower-std fixpoint, pre-push green (989 expectations; the test repairs staged on their own, green too). Not run: the full suite. Not measured: the digest's cost on a warm build (callgrind over the cargo build did not end in 10 minutes); an unchanged lower-std does not reach it.
Gate: green
Deviation: (a) the book is not made an input of the wrapper's record: the lowering's key already holds its digest and the walk already ran; fixed at the two causes in Body. The test (b) names, `a_book_entry_that_no_longer_verifies_is_not_kept`, is not in the repository, so no `rm -rf target` was removed.
Found: none
Needs: none
Changelog: A build after an edit of `nikaia.proofs` replaces each entry that no longer checks, so `--locked` accepts the book
Issue: wrong I7: the wrapper's record is not the cause; with the cached walks deleted or NIKAIA_FRESH_WALKS=1 the unfixed compiler walked and still left 14 of 18 bent lines, and `rm -rf target` did not help; the searched answer was dropped when the workers' books were merged
Friction: running tests rewrites the toolchain line of tests/compiler/nikaia.lock and packages/logic/nikaia.lock (reverted by hand); walk-version is red for a comment-only edit in bounds.rs
Reviewed: 6bcea80273c397c8fe39dfe6bf8fea3103f466ba148e4e9408dd4d263bffdcdf
Pushed: local 7572eb7fd9bdcea12353471b2e565414624ecda1
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfjX7jVQscs2HX8FFK
Supervisor: 2026-12-23: auto-accepted (Result/Deviation as written)
