1. **What cost the most:** the fix proved line 67 in a single file and in a scratch package, but the compiler package still left it checked. To find out why, I ran three scratch copies of the compiler package at about 7 minutes each, plus `check --search-unproved` (7 min). The copies misled me: without `nikaia.proofs.d` the book drops all its traces, so a copy always searches and proves. The real cause was stale trace adoption, and the fix was to refresh the book.
2. **What I had to look up:**
   - How trace adoption works (ADR-270 D19 as amended 2026-11-30, `bp_pre_walks`, `proofs_trace_adopted`).
   - That a prover change needs `lower-std --search-unproved` and a fresh `NIKAIA_LOWER_CACHE_SALT`.
   - What `nikaia.proofs.d` does (commit 0dfa2a7e6, #3444).
   - That a new test needs an empty `.bounds` file before `--bless`.
3. **Checks run, and the wasted ones:**
   - Useful: the old/new trace of line 67, the probe matrix on the old binary, the build cycle, the `--filter` tests, pre-push, and `lower-std --search-unproved`.
   - Wasted: three package copies (21 min), `check --search-unproved` on one file, and a `lower-std --search-unproved` without the salt, which reported "unchanged".
4. **One change that would have saved the most:** a builder.md line under bounds: "a prover change that proves more needs `NIKAIA_LOWER_CACHE_SALT=<fresh> nikaia lower-std --search-unproved`, and the book diff goes in the commit; until then the stored trace adopts the old walk."
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, "no D8 relation is proposed", was false. `at >= -1` was held; the returned element `in_the_file[0]` lost its list's end facts.
   - `knowledge: Ledger and bounds proofs | a probe of the compiler package after a prover fix passes only once the book is refreshed with --search-unproved and a fresh salt.`
6. **Traps the next builder will meet:**
   - Fact: Ledger and bounds proofs | A scratch copy of a package without its `nikaia.proofs.d/` drops every trace and searches every walk, so it proves things the real tree still adopts as unproved; do not compare against such a copy.
   - Fact: Ledger and bounds proofs | `lower-std --search-unproved` prints "unchanged" and refreshes nothing unless `NIKAIA_LOWER_CACHE_SALT` is set to a fresh value.
   - Fact: Core | A new test program needs an empty `NAME.bounds` before `--bless`, or no `.bounds` file is written and the proof is not pinned.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | The D4/D8 return paths are `bounding_return_relations` and `bounding_returned_value` in `bounds_walk.nika`, and `bounding_returned_read` adds a returned element's list end facts (#3312, commit 85275bfd).
   - Fact: Ledger and bounds proofs | `NIKAIA_LOWER_CACHE_SALT=x nikaia lower-std --search-unproved` took 4m11 (2026-12-07, before 85275bfd). It added 190 lines to the compiler's `nikaia.proofs` and newly proved `boundaries.rs:67`.
   - Fact: Ledger and bounds proofs | On the same date, a cached `nikaia check --bounds` of one compiler file took about 56 s, and an uncached one about 7 min.
