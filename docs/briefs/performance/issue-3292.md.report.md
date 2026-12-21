Result: done
Files: tools/bench-history.nika tests/compiler/tests/bench_history_page.nika tests/compiler/tests/bench_history_page.stdout .github/workflows/bench-history.yml
Commit: bench-history: a 1BRC panel and table section, counted daily by brc.nika
Body: tools/bench-history.nika page shows suite `brc`: a panel with a line per Nikaia program (variants ending in `.nika`), dashed at 1 codegen unit and solid at 16, its instructions over the fastest Rust program's at the same setting; the C++ entry human-lehuyduc is never the divisor (is_rust); and a 1BRC table section per program with millions of instructions and mispredictions and the ratio at either setting. The game table leaves brc out. The workflow's new step "Count 1BRC" (continue-on-error) runs `brc.nika -- 200000 --tsv`, keeps every non-Nikaia row as rust-brc.tsv on the branch keyed on Cargo.lock, the bench's Rust sources, benches/brc/human, rustc and g++ versions and the row count, passes it back as --rust-from, and pushes it. The earlier commit e405e8be holds items 1 and 2 (brc.nika in place of brc.sh and humans.sh).
Fixes: #3292
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter bench_history (bench_history_append, bench_history_page re-blessed with brc rows, diff reviewed: brc panel, lehuyduc not the divisor, a program at one setting only shows empty cells) ok; bench_brc_tsv ok; the workflow's key, check and rust-brc.tsv grep lines run by hand on the 20 000-row output (16 rows kept)
Gate: green
Deviation: brc history rows hold whole-run totals, not per-row figures: append wants i64 counts and per-row mispredictions are fractions (0.14 a row); the page's ratios are the same either way
Deviation: items 1 and 2 are one commit (e405e8be), as the table brc.nika prints needs the human rows
Found: none
Needs: none
Changelog: The benchmark history (research/performance) shows 1BRC: each Nikaia program's instructions over the fastest Rust program's, at 1 and 16 codegen units, counted daily by benches/brc/brc.nika
Issue: broke I9: Done when needs a dispatched run of bench-history.yml on Actions, which a builder cannot do
Comment: #3292 Built in e405e8be and this commit; left for the supervisor (needs GitHub): dispatch `bench-history` (gh workflow run bench-history.yml --ref main, after promote) and check the run appends `brc` rows to history.tsv and writes rust-brc.tsv on the branch bench-history. The first run builds the human programs (fetch.sh clones them from GitHub); later ones take their rows from rust-brc.tsv
Friction: `brc.nika --rust-from /abs/path` is refused by fs::Root::Dir(".") ("the name leaves the root"), as yaml's is; the workflow passes a relative path, so only a hand run with an absolute path meets it
Disk freed: target/brc-bench 93M removed; target/nikaia-project-tests 2.7G, / 8.4G free, no new cache entry over 100 MB
Reviewed: 2a4055416daedcfd9bfafca3a96b1d52a8e3a33090a0180276dddc0baabc538c
Pushed: local a83ad9230eb8c136e46aba95cc09ff6a5202124d
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-06: auto-accepted (Result/Deviation as written)
