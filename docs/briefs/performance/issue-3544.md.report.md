Result: done
Files: tools/bench-history.nika tests/compiler/tests/bench_history_page.nika tests/compiler/tests/bench_history_page.stdout
Commit: bench-history prints Table 1 of the 1BRC page from the daily count
Body: `brc_kind` becomes `brc_program(variant)` (label, author, link, build, style, language and mode, UTF-8 checked, patched, tokens at most, builds at x86-64), sheplu `v12_pairs` Safe Rust; `brc_table` prints Table 1's columns: per row (the run's count over 200 000, instructions to one decimal, mispredicted to two) at 16 codegen units at x86-64 and x86-64-v3, the `@safe` builds as their own rows, tokens from the size rows with `at most` and the `*` footnote; the 1-unit figures stay on the chart, where the `@safe` builds get a panel each and `16-v3` is not drawn. ai1's UTF-8 cell reads `names, once` (ai1.rs calls from_utf8 per name), not Table 1's `no`; the code links go to the source on GitHub, not the page's #code anchors.
Fixes: #3544
Pushed: local 4c2780ac2d4acd6e1990205359365aa58d84f2dc
Reviewed: 0d3e8fa17f2c43ff148822565c99fb9969c33878d0610a3aec5d8d7884589c81
Tests: bench_brc_tsv, bench_brc_tsv_disagrees (re-blessed: 16-v3, @safe and size rows), bench_history_page (re-blessed: every Table 1 program at 16 and 16-v3, @safe, sizes), bench_history_append, bench_history_marks pass; real `brc.nika -- 200000 --tsv` with human rows taken from --rust-from: exit 0 in 254 s, 2026-12-10 at 24f6f0495+diff (fast.nika 105.8 instr/row at 16, 100.2 at 16-v3; fast.nika@safe 157.1 / 150.1; 1brc.nika 164.8 / 164.9; ai2 158.0 / 143.2; sizes fast.nika 1603 tokens 0 unsafe, fast-unsafe 1981/13, ai2 1775/10)
Gate: green
Deviation: the code links go to the GitHub source, not the page's #code-* anchors, which break on research/performance/; naive.nika and naive.rs are rows beyond Table 1's; ai1's UTF-8 cell reads `names, once` (ai1.rs:116 calls from_utf8 per name) where Table 1 says `no`; the @safe builds get a panel each on the research chart
Found:
Needs:
Changelog: 1BRC table from the daily count: `brc.nika --tsv` counts 16 units at x86-64-v3, the every-check-kept builds of fast.nika and examples/1brc.nika, and each program's tokens and `unsafe` blocks; bench-history's 1BRC table carries Table 1's columns per row at x86-64 and x86-64-v3 with style, language and mode, UTF-8 check and tokens
Issue: meets I1-I13; item 1's "human programs use their v3-cu16 builds" needed the size rows taken from the cache too, which the issue left unsaid
Owner:
Comment: #3404 Table 1 on against-tuned-rust says ai1 checks no UTF-8, but benches/brc/src/bin/ai1.rs:116 calls from_utf8 once per name; the generated table (#3544) says `names, once`
Friction: none
Time: workflow before about 8 Nikaia builds and 23 callgrind runs; after 18 Nikaia builds, one more Rust cargo build (v3 cu16) and about 40 runs: locally the Nikaia and Rust part took 254 s at 200 000 rows; the first run after this change rebuilds the human programs once, since its cached rust-brc.tsv lacks the 16-v3 and size rows
Disk freed: none; target/nikaia-project-tests 2.2G, / 8.9G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: accepted (2026-12-10). The GitHub source links stand (the #code-* anchors break under research/performance/); the naive rows, ai1's 'names, once' cell (matches ai1.rs:116) and the @safe chart panels are fine.
