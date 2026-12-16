1. **Most time**: waiting on whole-package `check --bounds` runs, about 23 minutes each and six in all. The first one went over the 10-minute background default and was killed. Four at once ran out of memory (exit 137).
2. **Lookups the brief could have handed me**:
   - `check --bounds FILE` reports the whole package, file by file.
   - A `git archive` tree needs `packages/` beside `crates/`, or the check fails on `packages/json/nikaia.toml`.
   - The `.bounds` test format: the test file's own block only, with no `- proven checks` suffix.
   - ADR-prover-found-facts-v1 D16 and `bounding_by_frame` / `bounding_new_length` in `bounds_walk.nika`.
3. **Checks**:
   - Useful: package runs before and after 23c70b8d4 and at HEAD; small probes, about 0.1 s each; all 294 `.bounds` compared directly, 3 minutes; pre-push; clippy.
   - Wasted: the killed HEAD run; the parallel 074fd9010 run that was killed; the first archive without `packages/`; `nikaia fmt` on a whole file that HEAD never formatted.
4. **One change**: give solver briefs a "Measure" line naming one-binary `check --bounds` on `git archive` trees (with `packages/`), in the background with `timeout: 3600000`, at most two at once.
5. **What the issue lacked**:
   - `broke I7`: four candidate commits, none marked suspected, and no check that settles it.
   - `rules-gap`: no rule asks for a cheaper way to measure than `drive.nika --proved`, which builds a compiler per commit.
   - `knowledge: Core | check --bounds on any compiler .nika reports every file of the package, about 23 minutes.`
6. **Traps**:
   - Fact: Core | A whole-package `check --bounds` takes about 23 min and about 3-4 GB; run at most two at once, in the background with `timeout: 3600000`.
   - Fact: Core | `nikaia fmt crates/nikaia-compiler/src/bounds_walk.nika` rewrites about 630 lines at 66d310975 (074fd9010's rule never applied), so restore HEAD's text and re-apply your edit.
   - Fact: Ledger and bounds proofs | A `tests/compiler` `.bounds` file holds only the test file's block, with no ` - proven checks:` suffix; bless does not write one.
7. **For the next builder in this area**:
   - Fact: Ledger and bounds proofs | Compiler package by `check --bounds` (2026-12-15, binary 66d310975): 4980/6590 indexes and 2421/3721 operations; 4982/6590 and 2423/3721 after 50d4cd34.
   - Fact: Ledger and bounds proofs | 23c70b8d4 added 14 unproved operations and 7 unproved indexes; 7ddd93cc2 and 074fd9010 added no unproved operation (one-binary runs, 2026-12-15).
   - Fact: Ledger and bounds proofs | The facts kept across a call that only grows a list live in `bounding_by_frame` (`bounds_walk.nika`), and a length renamed there needs `old >= 0`.
