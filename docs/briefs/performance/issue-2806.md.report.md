Result: done
Files: README.md website/research/performance/index.md benches/game/README.md benches/game/json/README.md
Commit: benches/game: every figure re-counted on the audit-clean lock (Nikaia 0.0.1557, k-nucleotide against Rust #3, json now 1.20x / 0.89x / 0.83x serde_json), the commit of the lock named
Body: Three local commits. (1) 743660e9 fannkuch-redux speed.nika: b866987fc had turned the reverse table's `for i in 0..k` into `0..<k`, so reverse[k] no longer reversed k+1 items and the program printed 62058 / Pfannkuchen(10) = 383 (game.nika stopped on it); now `0..<k + 1` (the range_spelling guard refuses an inclusive head), prints 73196 / 38. (2) 898eb049 k-nucleotide reference is Rust entry #3 (hashbrown + std::thread, game page knucleotide-rust-3.html, 3.28 s): #7 links tokio-threadpool 0.1 and #6 links fxhash (RUSTSEC-2025-0057, unmaintained), so #3 is the fastest clean entry, no std-thread port needed; futures, tokio-threadpool, itertools and num dropped; cargo update moved only hashbrown 0.17.1->0.17.2 (serde_json's indexmap). cargo tree -i: tokio-executor, crossbeam-utils 0.7.2, memoffset 0.5.6 all came only through tokio-threadpool 0.1 (crossbeam-deque 0.7 / crossbeam-epoch 0.8). (3) b9819bb3 every table row re-counted with game.nika on 898eb049's lock, commit named in benches/game/README.md and json/README.md; json's "where behind" text rewritten as history (both causes removed by earlier json commits); website and README.md wording updated (three speed programs below Rust, json below serde_json on large/deep). Changelog proposal: "benches/game: k-nucleotide counted against Rust #3, the lock audit-clean, every figure re-counted".
Fixes: #2806
Reviewed: e485795984691aeb5e7bafdaec3d515b421df22320ac602b7aa8a1590ff4acf2
Pushed: local b9819bb3d00bcabd38405625e9c1bdecfeaeb92c
Tests: cargo audit -q -n -f benches/game/Cargo.lock reports nothing (exit 0; cargo-audit 0.23.0, DB fetched 2026-11-23); NIKAIA=$NIKAIA_OLD nikaia run benches/game/game.nika on 898eb049 exit 0, every problem the same output at both settings (8.5 min); speed.nika 10 printed 62058/383 before the fix and 73196/38 after; pre-push green with page-examples green.
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: benches/game: k-nucleotide counted against the Benchmarks Game's Rust #3 (std threads) instead of #7, whose tokio 0.1 crates are unmaintained; the lock is audit-clean and every figure is re-counted on it
Issue: complete
Owner: none
Comment: none
Friction: cargo-audit was not installed (3.5 min `cargo install --locked cargo-audit`); the first full game.nika run stopped on the fannkuch-redux speed output, a regression from an earlier range-spelling commit no test runs.
Disk freed: target/game-bench (598 MB) removed; target/nikaia-project-tests 1.8G, 8.8G free on /; no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
