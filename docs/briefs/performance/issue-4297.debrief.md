1. **Most time:** waiting on cycles. Changing `bounds_*.nika` made every `lower-std` re-prove std, and I needed two of those cycles. The second was forced by pre-push's `walk-version` check, which I only learned about at pre-push. The touched-test runs then took about 30 minutes each. Writing a reliable callgrind caller-count script also took about 4 turns.
2. **Looked up:** the `WALK_VERSION` x.y rule and an earlier commit that raised y. Also how to cut text after `find` (`before(at.start)`, NK1214), the `drain()` loop for taking elements out, and that `Text` is already a view (`ref String` is redundant).
3. **Checks run:** callgrind (base, two steps, and gate.nika for both binaries), the logic package tests, `it` filters, the tests/compiler filters, the ledgers check and refresh, clippy, pre-push and a commit dry-run. **Wasted:** the first pre-push before the version raise, the first clippy and package-test run (both redone after step 2), and the first `lower-std` (it stopped on NK1214).
4. **One change:** builder.md should say that a change to `bounds_*.nika` must raise `WALK_VERSION` (x or y) in `bounds_proven.nika` before the first cycle.
5. **What the issue lacked:**
   - `broke I5`: the Done-when figure of 2.4 M has no measurement behind it. The listed name copies come to about 0.9 M of 4.6 M calls.
   - `rules-gap`: the issue doesn't say which allocator entry points make up its 4.68 M count.
   - `knowledge: Prover | LgLin.terms order (lg_terms_cmp, by name) decides elimination order, so keying atoms by number is a decision, not a refactor.`
6. **Traps for the next builder:**
   - `Fact: Prover | A change to any bounds_*.nika fails pre-push's walk-version until WALK_VERSION in bounds_proven.nika is raised (y when the walk proves the same), so raise it before the first lower-std.`
   - `Fact: Measuring | check's callgrind count includes orchestrator::cache::entries (read_dir, CStr::to_owned, Path::join), which grows with target/nikaia-project-tests, so subtract it or measure both binaries back to back.`
   - `Fact: Prover | The bounds walk's arena grows only through its own methods, so every node is counted and variable_ids/variable_numbers need no uncounted fallback there; prover_walk's arena does need one.`
7. **For the next builder in this area:**
   - `Fact: Measuring | Allocator calls are the call counts into __rust_alloc+realloc+dealloc+alloc_zeroed, from callgrind_annotate --tree=caller --inclusive=yes --threshold=100 summed over the "<" lines above each "*" line.`
   - `Fact: Measuring | check of byteset_every_search_is_the_byte_by_byte_one.nika: 3,986,532 allocator calls, 1,747.4 M Ir at 11be34584 (2026-12-20); gate.nika 3,016,976 / 1,017.7 M.`
   - `Fact: Measuring | Next sites at 11be34584: Text fmt write_str 155k (lg_copy f"v{n}", called_frame, changed_by_frame), BTreeMap<Text,i64> clone 70k, path_of 60k, TermArena::at clones 97k (bounding_join_candidates 46k).`
