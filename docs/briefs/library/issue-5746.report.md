Result: done
Tests: compare.sh against 7529c64: 346 of 346 grammars and 133 of 133 files the same, with and without WINNOW_GRAMMAR_EDGES=1; transplant.sh: 651 passed, 0 failed, 38 ignored (627 in the full run, plus 24 doctests rerun alone after the disk had filled); nikaia test --project packages/parser-generator --both-settings: 12 passed; tests/compiler: 258 grammar and std-format programs, 253 passed and 5 re-recorded, those 5 then green under both settings; packages http1, toml, yaml, seven examples, tests/page-examples, tests/build-time and tests/language: all passed; `it` with specification:: and grammar: 100 passed, with parse_error::, parser::, manifest::: 19 passed; check-unsafe-crates.sh on task-block with Miri: green; a broader run of about 490 compiler programs was stopped because it filled the disk, so not every `.stderr` test ran
Gate: green (pre-push on the staged files; its `expectations` step was skipped, since no compiler source was staged)
Deviation: the pins were committed after the package was written and compared, not before, because the old binary was used for the comparison; three of the five re-recorded outputs gain `in item N` through a byte that is not UTF-8 in a stream, not through a written cut as item 1 says, and I took them as the same change
Found: none
Needs: none
Changelog: Grammars: an error that a cut `=>` or a byte that is not UTF-8 decides inside a repetition now says which item it was in (`in item 2`).
Issue: wrong I-number not looked up (I did not open docs/issues.md): item 1 names only a cut as the cause of the new `in item N` line, but invalid UTF-8 in a stream gains it too; the *What changed* list was otherwise right
Owner: none
Comment: #5074, the pin is at 7529c64 and packages/parser-generator reads and writes the third argument of `recover`, so the engine side is there; the syntax in Nikaia's own grammars is still to build
Friction: the full disk, which broke the transplant doctests, and a test filter on `nikaia.toml` that pulled in programs building whole projects and ran about 20 minutes for nothing
Pushed: local ee9957148b5d1cca45be15f61b1f2b9e6f400a60
Commit: parser-generator: `recover` with a value, as winnow-grammar 7529c64 writes it
Files: Cargo.lock Cargo.toml crates/unsafe/task-block/Cargo.lock crates/unsafe/task-block/Cargo.toml examples/access-log/nikaia.lock examples/c-library/nikaia.lock examples/calc/nikaia.lock examples/config/nikaia.lock examples/crate-ledger/nikaia.lock examples/escaping/nikaia.lock examples/foreign-runtime/serve/nikaia.lock examples/hello-http/nikaia.lock examples/inventory/nikaia.lock examples/json/nikaia.lock examples/k-nucleotide/nikaia.lock examples/n-body/nikaia.lock examples/report/nikaia.lock examples/sqlite/nikaia.lock examples/tally/nikaia.lock examples/trend/nikaia.lock packages/logic-sound/nikaia.lock packages/logic/competition/nikaia.lock packages/logic/nikaia.lock packages/logic/rod/nikaia.lock tests/build-time/nikaia.lock tests/compiler/nikaia.lock tests/compiler/tests/a_catch_arm_naming_parse_error_over_a_stream_walk_takes_only_it.stdout tests/compiler/tests/a_column_no_label_reads_is_not_checked_as_utf8.stdout tests/compiler/tests/a_stream_grammar_reads_bytes_that_are_not_utf8.stdout tests/compiler/tests/grammar_a_cut_failure_wins_over_a_farther_try.stdout tests/compiler/tests/grammar_recover_takes_a_cut_inside_its_rule.stdout tests/language/nikaia.lock tests/page-examples/nikaia.lock tools/alethe/nikaia.lock tools/grammar_move/nikaia.lock tools/nik_crab/nikaia.lock tools/nik_route/nikaia.lock tools/registry/nikaia.lock packages/parser-generator/README.md packages/parser-generator/nikaia.contracts packages/parser-generator/nikaia.derived packages/parser-generator/nikaia.lock packages/parser-generator/nikaia.proofs packages/parser-generator/src/analysis.nika packages/parser-generator/src/codegen_edge.nika packages/parser-generator/src/codegen_expr.nika packages/parser-generator/src/codegen_rule.nika packages/parser-generator/src/codegen_stream.nika packages/parser-generator/src/frame.nika packages/parser-generator/src/keeps.nika packages/parser-generator/src/model.nika packages/parser-generator/src/parser.nika packages/parser-generator/src/recover.nika packages/parser-generator/src/show.nika packages/parser-generator/src/streams.nika packages/parser-generator/src/validator.nika packages/parser-generator/tests/expand_recover_value.args packages/parser-generator/tests/expand_recover_value.in/recover_value.grammar packages/parser-generator/tests/expand_recover_value.stdout
Fixes: #5746

> The grammar generator written in Nikaia now matches winnow-grammar 7529c64, including `recover(rule, sync, |error, range| value)`. Both pins name that commit. The work is in two local commits, not pushed; the second carries `Fixes #5746`.
> 
> **How I checked it**
> - **`compare.sh` against 7529c64:** 346 of 346 grammars and 133 of 133 files are the same, with and without `WINNOW_GRAMMAR_EDGES=1`. That includes all seven grammars of `recover_value_test.rs`.
> - **`transplant.sh`:** 651 passed, 0 failed, 38 ignored. The disk filled up during the doctests, so I freed space and reran only those; the total combines both runs.
> - **Package tests:** 12 of 12 pass under both settings. The new one, `expand_recover_value`, expands `recover` with three arguments:
>   - without a cut, with a cut, and with a cut that has to be noted
>   - in a stream
>   - the refusal of a fourth argument
> 
>   Its output equals the macro's. The old package silently ignored the closure.
> - **On the new pin:** these are all green:
>   - the 258 compiler test programs that use grammars, after the re-recording below
>   - the packages and examples that own grammars, and the language, build-time and page-example tests
>   - the Rust tests for parsing, manifests, grammars and the specification
>   - Miri for `task-block`, and pre-push
> 
> **Recorded outputs:** five changed, each by exactly one added `in item N` line, and I checked each number against its input. Three of the five come from a byte that is not UTF-8 in a stream, not from a written `=>` cut. The issue mentions only cuts.
> 
> **Not checked**
> - Pre-push skips its `expectations` step when no compiler source is staged, so I did not run every `.stderr` test.
> - I stopped one broader run of about 490 programs because it filled the disk, and ran smaller selections instead.
> 
> **Left as it is**
> - `benches/json/README.md` still names `fd0ec50`, because it dates a measurement.
> - The disk has about 2 GB free, which is tight for the next build.
> - My clean-up was refused, so `/tmp/wg-src`, `/tmp/wg-check` and `/tmp/fmtsrc` are still there and can be deleted. The git-ignored link `oracle/crate` points into `/tmp/wg-check`; `compare.sh` makes it again on each run.
