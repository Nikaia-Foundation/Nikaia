1. Build cycles cost the most: seven `cycle.sh` runs of roughly 10 to 25 minutes each. Two of them died on the same bootstrap error: the old binary lowered `with` wrongly, so the clones could only go one build later. The final checks took about another hour.
2. I looked up who owns NK1308 (#2302, #2484, #4430, found through `gh`), ADR-raw-sinks-1 D15-D20, how `scripts/warnings.nika` picks its trees, and that `scripts/ledgers.nika -- --refresh` is needed after editing a package.
3. Ran: fixpoint, clippy, fmt, pre-push (three full runs), all changed test programs, package tests, ledgers, two `it` modules. Wasted: a pre-push run turned red by a `.stderr` I had blessed with the old warnings; two `nikaia check` runs on compiler files, killed after minutes; `--only area-tests`/`walk-version`, which only skipped and which I first reported as green.
4. In the brief: "run `nikaia fix` on `tests/compiler` first". Those small programs showed most of the wrong warnings within minutes, before any compiler cycle.
5. Judged by `docs/issues.md`:
   - `broke I9`: item 3 orders work that #2302, #2484 and #4430 own and that waits for them.
   - `rules-gap`: a sweep issue does not say what to do with tests whose subject is the warned form.
   - `knowledge: Core | nikaia check of one file in crates/nikaia-compiler/src takes about 4 minutes or more; read lower-std --findings instead.`
6. Traps:
   - Fact: Lowering | A `.nika` edit in the compiler that needs a lowering fix from the same change goes in one build after the fix, since the old binary lowers it first.
   - Fact: Tests and the gate | `--bless` also rewrites an existing empty `.stderr`, so a test that pins silence is blessed only with the fixed compiler, or its `.stderr` is emptied again.
   - Fact: Tests and the gate | `parser_grammar_trivia` and `parser_grammar_words` count tokens of other test programs, so editing `drive_docs.nika` or `gate_full_dry_run.nika` needs their `.stdout` re-recorded.
7. For the next builder in this area:
   - Fact: Warnings sweep | `nikaia lower-std --findings > target/F`, then `nikaia run scripts/warnings.nika -- --update --report target/F PATHS`; delete by hand the census lines of programs that now pin a `.stderr`.
   - Fact: Warnings sweep | 526 warnings left, 524 of them NK1308 (429 in the compiler), 2026-12-22, 3bf191f08.
   - Fact: Warnings sweep | `nikaia fix` over 26 `packages/logic` files took about 12 minutes, 2026-12-22, on the build of 0343c0bb4.
