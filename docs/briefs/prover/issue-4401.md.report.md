Result: done
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia/src/bounds.rs tests/compiler/tests/a_walk_kept_by_another_walker_leaves_the_book_whole.nika tests/compiler/tests/a_walk_kept_by_another_walker_leaves_the_book_whole.stdout
Commit: A build that writes nikaia.proofs takes a kept walk's record only from its own walker x.y
Body: Kept walks (D19) are keyed by WALK_VERSION's x alone, so a book-writing build took walks, and found- walks, recorded by a walker of another y or another compiler. keep_recorded marked only that walker's asks asked. The questions only kept walks ask, which the checker's own walk does not ask (the found facts of a multi-file package, ADR-prover-found-facts-v1 D4), were then pruned, and a `--locked --no-cache` fresh walk found no entry for them. The record now starts with `v x.y` (bounds_walk_recorded, in Nikaia). A writing build reads it only where it names this x.y (bounds_walk_record_ours); else it walks again. Builds that do not write the book still take any walk of the same x, as before. WALK_VERSION 10.2 -> 10.3 (y: keys unchanged). Walks already kept, which carry no `v` line, are walked again once by writing builds.
Fixes: #4401
Tests: new a_walk_kept_by_another_walker_leaves_the_book_whole (two files, build, kept walks recorded as `v 0.0` with their asks dropped, rm target, build: book unchanged; `--locked --no-cache` 0) passes --both-settings on the fixed build; on the unfixed one ($NIKAIA_OLD 1ba4e7a7b) it failed: `book unchanged: false`, `--locked --no-cache: 1, refused: true`. On a copy of packages/parser-generator with the same edits to its kept walks: 4119 diff lines on the old binary, 0 on the new, locked 0; an untouched warm cache is still taken (no walk rewritten, book unchanged). a_cache_hit_does_not_hide_a_missing_proof ok; cargo test --lib bounds:: ok; clippy, cargo fmt, nikaia fmt, lower-std fixpoint and pre-push green (walk-version, area-tests bounds_ prover_, expectations 974)
Gate: green
Deviation: To build step 1 is shown in another shape: the issue's exact book (7cd28ebf7) needs a 9.x walker, and no 9.x binary is kept here (building one needs a second target/). The prune and the `--locked --no-cache` failure were reproduced by editing kept walks to look like another walker's, on parser-generator and in the new test
Found: none
Needs: none
Changelog: Fixed: a warm-cache build no longer drops nikaia.proofs entries when its kept walks were recorded by another walk version: a build that writes the book takes a kept walk's record only from a walker of its own x.y, and walks again otherwise (#4401)
Issue: wrong I7: the suspected opened walk of c7d898cea (the fix for #4221) never runs in parser-generator (no unproved-checks, 0 `opened` lines in its book), and cache-served questions were counted as asked. The cause is the walk key, which holds only `x`: a kept walk from another `y` or compiler marks a subset of what this walker asks
Owner: none
Comment: #4401 Cause: kept walks are keyed by WALK_VERSION x only, so a book-writing build adopted walks recorded by another y/compiler and marked only their asks; questions only kept walks ask (found facts across files) were pruned. A walk record now names its walker x.y and a writing build takes only its own. D19's sentence "takes it only where the book still holds every answer" could add "and this walker's x.y recorded it" (supervisor's ADR edit). Two branches at the same x.y with different walkers still share records
Friction: none
Disk freed: 2.1G (scratch 1.3G, own cargo dir 780M); target/nikaia-project-tests 1.2G, / 21G free; no new cache entry over 100 MB
Reviewed: 8f8e150eb74bdbd710ceace2801b5887fe8c1ae5404cec8a4587479128e263d5
Pushed: local d83a9123d34d838d88befec5b6c0b4d042f43969
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-20: auto-accepted (Result/Deviation as written)
