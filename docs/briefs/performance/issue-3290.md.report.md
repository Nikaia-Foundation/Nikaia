Result: done
Files: scripts/site-build.sh website/research/performance/index.md
Commit: research/performance: show the daily chart and table of the benchmark figures against Rust
Body: 5942a86d game.nika --tsv (+ --rust-from, --dry-run for the test); also fixes its sh helper, refused at run time by the raw-sinks option check (script began with /), so HEAD's game.nika ran no table at all; 7db13049 tools/bench-history.nika append/page + seed (README 2026-11-23); a27a290f workflow; this commit splices chart.svg and table.md into the page at a marker, falling back to the README link.
Fixes: #3290
Tests: bench_game_tsv, bench_history_append, bench_history_page green --both-settings (bench_game_tsv differs on HEAD's game.nika: no --tsv, prints an empty table); real n-body --tsv: rust 196424537, first 325472381, speed 249475136; table mode n-body runs; workflow shell run twice against a bare origin (orphan create, then fetch, rust.tsv key reuse); site splice run on page output; pre-push green
Gate: green
Deviation: seed rows are README per-unit figures times units (reverse-complement rust 1.9/unit rounds its ratio to 21.5 against the README's 21.12); page takes an optional --rustc for the table's line; game.nika --dry-run prints fixed counts so the test runs without valgrind
Found: `fn main() { println(f"{2.0.ln()}") }` exits 101 at rustc "can't call method `ln` on ambiguous numeric type `{float}`", should print 0.693... (a float literal is f64, Part I); cause suspected in the emitter's method call on a float literal receiver (no suffix written), check: emit the snippet and look for `2.0.ln()` without `_f64`
Needs: none
Changelog: Benchmark history | The website's performance page shows each Benchmarks Game program's instructions against its Rust entry, counted daily by the workflow bench-history, as a 30-day chart and the newest table.
Issue: I9 broken: Done when needs a workflow run on Actions; the brief left open which setting (checks off) and cpu (x86-64-v3) the history counts, chosen as the README's speed columns
Comment: #3290 Supervisor: run `gh workflow run bench-history.yml --ref main` once after the push; it creates the branch bench-history from the seed and starts website.yml; Done when holds when research/performance shows the chart.
Friction: none
Disk freed: target/issue-3290 deleted; target/nikaia-project-tests 1.3G, / 14G free
Reviewed: 1445ee07fcac77d958ffa5c7f5364a37d921b464a3bafd1731b7b8dbf170847f
Pushed: local a82b2520f838144193ab1d7440737b239e4c3d53
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
Supervisor: 2026-12-05: auto-accepted (Result/Deviation as written)
