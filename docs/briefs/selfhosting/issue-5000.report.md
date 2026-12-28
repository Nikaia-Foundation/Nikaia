Result: partial, the per-byte condition misses narrowly: `cut` costs 71.5 instructions per byte in the large file against 64.9 in the small one, a ratio of 1.102 where 1.10 is allowed; every other *Done when* point holds; committed locally as 88c25098 with `(#5000)`, not `Fixes`
Tests: `nikaia test --both-settings` with the filters grammar_a_cut_range (1), at_the_last_match (2), parser_grammar_ (9) and same_line (4), all passed; the new test also passes on the old compiler, since it holds unchanged answers; old and new `cut` agree on 3,000,000 random cases; `nikaia grammars` finds 0 differences in the files directly in tests/compiler/tests (5493 same, 27 refused by both) and in crates/nikaia-compiler/src (332 same), and with subfolders 1 file under known/ that differs on the old compiler too; callgrind on both files: `cut` 67,815,566 to 5,833,714 and 689,949,955 to 48,207,640
Gate: green
Deviation: the first question is not a separate check before the search but the first step of a walk back from the last run, and the search runs only when a look ahead left runs past the end, because that was the cheapest shape on both files; the new test writes `text(alpha1) (alpha1+ "!")?` because `alpha1 (alpha1+ "!")?` was refused
Found: in a grammar `alpha1 (alpha1+ "!")?` is refused with NK1171 "Grammar has no rule called `alpha1`", while `alpha1 ("c" "!")?` works; cause not looked into
Needs: supervisor decision, is a per-byte ratio of 1.102 close enough to close "A generated parser takes longer per range the longer the file is" (#5000), given that the large file calls `cut` 7.9 % more often per byte and each call costs only 2.1 % more?
Supervisor: 2026-12-28: accepted, a ratio of 1.102 is enough: the growth with the file's length is gone (2.1 % per call), the rest is that the large file calls `cut` 7.9 % more often; the issue is closed once 88c25098 is on develop; the finding is #6052
Changelog: Parsing with a generated parser takes fewer instructions, and finding the end of a range no longer gets slower as the file grows.
Issue: rules-gap, the limit on instructions per byte also counts how often each file calls `cut`, which differs by 7.9 % between the two files, so instructions per call would have measured the defect itself; also its "before" figures (50.1M and 513.4M at 89cb1827aa) are lower than those at 0f5261ce8c (67.8M and 689.9M), reason not determined
Owner: none
Comment: #557, `cut` went from 67,815,566 to 5,833,714 instructions on check_core_call (89,882 B) and from 689,949,955 to 48,207,640 on bounds_walk (673,865 B); the whole Nikaia grammar went from 336,992,020 to 275,009,667 and from 2,874,134,668 to 2,232,385,999, against 226,343,650 and 1,836,597,208 for the Rust grammar (callgrind, 2026-12-28, 88c25098 against 0f5261ce8c)
Friction: building and measuring two earlier versions of `cut` before comparing the shapes by their machine code in scratch, which would have shown the cheapest one without a build
Pushed: local 88c250983486b967d0bb485340cf76bb6adb6fd0
Commit: A range's end is searched from the young end of the skipped runs (#5000)
Files: crates/nikaia-std/src/runtime/line_breaks.nika crates/nikaia-std/src/runtime/lowered.rs crates/nikaia-std/src/runtime/lowered/line_breaks.rs crates/nikaia-std/src/runtime/nikaia.proofs tests/compiler/tests/grammar_a_cut_range_passes_over_a_look_ahead.nika tests/compiler/tests/grammar_a_cut_range_passes_over_a_look_ahead.stdout

> The work for "A generated parser takes longer per range the longer the file is" (#5000) is built and committed locally as `88c25098`. One *Done when* condition misses by a hair, so the commit says `(#5000)`, not `Fixes`.
> 
> **The miss:** `cut` may cost at most 10 % more instructions per byte in the large file than in the small one. It costs 10.2 % more (71.5 against 64.9).
> - **Cause:** the large file calls `cut` 7.9 % more often per byte. Each call costs only 2.1 % more (17.7 instructions against 17.4), so what is left is mostly the input, not the file's length.
> - **Why I stopped there:** another version would probably have met the limit, but only by making ranges with nothing to cut slower. I dropped it.
> 
> **Decision for you:** if 1.102 is close enough, the issue can be closed as it stands.
> 
> ## What works now
> `cut` walks back from the last recorded run. It searches only when a look ahead left runs past the end of the range, doubling its step back and then halving.
> 
> The count confirmed the suspected cause. In both files the answer was the last run in about 99 % of calls, and otherwise the one before it.
> 
> Instructions by callgrind, for the comment on #557, which I can't post:
> 
> | | `check_core_call`, 89,882 B | `bounds_walk`, 673,865 B |
> |---|---|---|
> | `cut` before | 67,815,566 | 689,949,955 |
> | `cut` now | 5,833,714 | 48,207,640 |
> | Nikaia grammar before | 336,992,020 | 2,874,134,668 |
> | Nikaia grammar now | 275,009,667 | 2,232,385,999 |
> | Rust grammar | 226,343,650 | 1,836,597,208 |
> 
> Both files are far below the quarter of the issue's table that it allows. "Before" is today's `HEAD`, which is higher than that table (50.1M and 513.4M); I did not find out why.
> 
> ## How I checked it
> - **Same answers:** old and new `cut` agreed on 3,000,000 random cases, 1,924,062 of them with more than three runs past the end.
> - **`nikaia grammars`:** no differences in the 5,520 files directly in `tests/compiler/tests` or the 332 in `crates/nikaia-compiler/src`. With subfolders, one file differs: `known/a_doc_comment_with_nothing_after_it_is_refused.nika`. It is marked there as a known defect, and the old compiler differs on it too.
> - **New test:** `grammar_a_cut_range_passes_over_a_look_ahead` covers the three cases the issue names. Its expected output was recorded with the old compiler, so it passes there too; it guards the answers, not the speed.
> - **Other checks:** the related grammar tests, clippy and `pre-push` are green, and there are no new unproved indexes or operations.
> 
> ## Also seen
> In a grammar, `alpha1 (alpha1+ "!")?` is read as a call to a rule named `alpha1` and refused with NK1171, while `alpha1 ("c" "!")?` works. I wrote `text(alpha1) (alpha1+ "!")?` in the new test instead, and did not look into the cause.
