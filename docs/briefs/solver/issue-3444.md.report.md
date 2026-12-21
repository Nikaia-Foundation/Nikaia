Result: done
Files: crates/nikaia-std/src/compiler/proofs_answers.nika crates/nikaia/src/sysroot.rs crates/nikaia-std/src/compiler/lowered/proofs_answers.rs crates/nikaia-std/src/compiler/lowered/lsp.rs crates/nikaia-std/src/compiler/lowered/check_takes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs crates/nikaia-std/src/compiler/nikaia.proofs.d/5c53feeb4c920eb21490a17a9fb73cb3dfb7703a9cc499ff2242c9f3ba585709 crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/a_book_that_lost_a_long_certificate_searches_its_walks_again.nika tests/compiler/tests/a_book_that_lost_a_long_certificate_searches_its_walks_again.stdout tests/compiler/tests/a_cached_lowering_is_lowered_again_once_the_book_proves_its_check.nika tests/compiler/tests/a_cached_lowering_is_lowered_again_once_the_book_proves_its_check.stdout tests/compiler/tests/the_committed_lsp_uri_path_writes_its_proved_addition.nika tests/compiler/tests/the_committed_lsp_uri_path_writes_its_proved_addition.stdout
Commit: nikaia.proofs: a lost long certificate, or a book that proves more, lowers again; the compiler's side file committed
Body: Cause of #3444: the proof of lsp.nika:270 rests on a certificate over 4 KiB, kept in nikaia.proofs.d/ (ADR-270 D4), which was never committed; without it the `proved @` entry reads as missing, the walk's trace still matches, and the walk was adopted with the check not proved, while --bounds (no book) searched and proved. Three fixes: proofs_book_read keeps no trace where a `proved @` line has lost its side file (as for an untrimmed log), so its walks are searched again; the lowering cache record names the questions asked without an entry (`m KEY`, after `r 2`), and a book that answers one since lowers the file again (before, a warm cache wrote lsp.rs checked after --search-unproved proved it); sysroot.rs adds the package's nikaia.proofs to the whole-package cache key (a book changed alone re-lowered nothing). Book refreshed with --search-unproved and the side file committed: lsp.rs:245 and check_takes.rs:1221 proved again. Rust added: 7 lines in sysroot.rs tools_inputs/lower_std (cache key, existing Rust; for #557 / #125).
Fixes: #3444
Tests: three new programs, each failed before (old binary): a_book_that_lost_a_long_certificate... ("the side file gone: checked"), a_cached_lowering_is_lowered_again... ("warm cache: checked"), the_committed_lsp_uri_path... (false on HEAD's lsp.rs); with a_stale_trace_is_searched_again..., lower_std_cache_count/doc_edit/signature_change/tested_file_proved_once, --both-settings: all 8 pass; lower-std fixpoint after the build (unchanged, book and lowered.rs same); cargo fmt, clippy, sysroot:: unit tests
Gate: green
Deviation: one commit for the fixes and the re-lowered output: the generated book and lowered.rs carry both, so they were not split; the report's --bounds conditions were left as they are (the report reads no book by design; the disagreement was the lost side file, not other fact budgets)
Found: none
Needs: none
Changelog: A proof whose certificate lives in nikaia.proofs.d is no longer lost silently: a book whose side file is missing searches its walks again, a cached lowering is redone once the book proves a check it left, and the compiler's side file is committed (lsp.rs and check_takes.rs proved again)
Issue: wrong I7: neither a fact budget nor the simplex change; the `proved @` entry's side file nikaia.proofs.d/ was never committed, and "64 asked" counts axioms and ledger facts besides the 32 nearest; rules-gap: an issue about a lost proof could be asked to name the book entry and its side file (diff of nikaia.proofs between the two commits)
Friction: a delta-debug over 2733 traces and two tree cycles were lost because nikaia.proofs was copied without nikaia.proofs.d, and a warm lowering cache undid a refreshed book
Comment: none
Owner: none
Disk freed: scratch copies (about 2 GB); target/nikaia-project-tests 2.0G, / 32G free, no new cache entry over 100 MB
Reviewed: 58a6fb9eca7d9ec38b89b3a5dabe2f904f93ba410710824a4dbee5cbdf64d786
Pushed: local 0dfa2a7e623515a5fae7997e0056596295ec8945
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
Supervisor: 2026-12-07: auto-accepted (Result/Deviation as written)
