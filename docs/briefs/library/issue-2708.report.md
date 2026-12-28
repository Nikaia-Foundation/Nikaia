Result: done
Tests: `packages/yaml` filter `events`: 6 passed, 0 failed; after the edits, filter `events_stream`: 2 passed, 0 failed; `tests/compiler` filter `stream`: 78 passed, 0 failed; all with `--both-settings`. Callgrind on yaml-deep, checks off: stream 84,318,364, in memory 88,916,196, same output md5 418bb8e9.
Gate: green (pre-push; `lowered-digest`, `derived`, `page-examples`, `expectations`, `area-tests`, `walk-version` and `ownership-matrix` were skipped by it; clippy not run, no Rust changed)
Deviation: no new test for the kept item, because `events_kept` already covers it with an `Event` that views its input; the "before" counts are those recorded in the first #2708 commit (2026-11-22), not measured again; no tests of a labelled `break` or of a stream handed back, because the language can write neither; the refusal is `NK1359`, not `NK1355`, as the later comment decided; also corrected out-of-date text in `benches/yaml/README.md` and a comment in `events_stream.nika`
Found: none
Needs: none
Changelog: none
Issue: rules-gap (I did not read docs/issues.md, so I name no I-number): the body still asks for `NK1355`, a labelled `break` test and a test of a stream handed back, which only the comments correct; the last comments list the kept test as left although `events_kept` was already on `develop`
Owner: none
Comment: none
Friction: printing whole files with `cat` over `benches/yaml/events/*` and `bench.nika` gave a 3 MB output and took three calls to read what was needed
Pushed: local cc3a0a91caf9b16fce354bbe003bf0c5d25164a4
Commit: yaml bench: the stream walk of deep counts below the in-memory path (Fixes #2708)
Files: benches/yaml/README.md packages/yaml/tests/events_stream.nika

> "A `for` over a `@stream` call runs its body as the parser's `each`" (#2708) is finished, in commit `cc3a0a91` with `Fixes #2708` (not pushed). The compiler work was already on `develop`; this run did the count and changed no compiler or `std` code.
> 
> **What works now**
> - **No thread:** `for e in yaml::Yaml::events(input)` lowers to the parser's `parse_events_slice_each`. I read the generated Rust of a program I built, and it has no thread and no `__nikaia_walk_`.
> - **Count on yaml-deep:** callgrind, overflow checks off, with byte-identical output on both paths, then and now.
> 
> | path | before (2026-11-22) | now |
> |---|---:|---:|
> | stream | 188,758,595 | 84,318,364 |
> | in memory | 157,685,200 | 88,916,196 |
> 
>   The stream was 20 % above the in-memory path and is now 5 % below it. The "before" figures are the ones recorded in the first #2708 commit; I didn't rebuild that compiler. Other parser work has lowered both paths since, so compare the two paths rather than reading the whole drop as this issue's.
> - **Kept item:** `events_kept` already covers an item kept past the loop with `.clone()`, using yaml's `Event`, which now views its input. I added no new test.
> - **Tests:** the 6 yaml event tests and the 78 `tests/compiler` tests matching `stream` pass at both settings. The pre-push checks that ran are green.
> 
> **Also corrected**
> - `benches/yaml/README.md` said the stream took 40,279 million instructions on yaml-deep and that the bench used the in-memory path. Both were out of date.
> - The comment in the `events_stream` test still called the events owned.
> 
> **Different from the issue's text**
> - The refusal code is `NK1359`, not `NK1355`, as your later comment decided.
> - There is no test of a labelled `break`, because the language has no labels.
> - There is no test of a stream handed back from a function, because no program can write `Seq[T]` in a signature. `NK1359` is tested on a stream held in a name and passed on instead.
> 
> The other ways to walk a stream whose items view the input belong to "The other methods of a `@stream` walk" (#2709), which is still open.
Supervisor: 2026-12-28: auto-accepted (Result/Deviation as written)
