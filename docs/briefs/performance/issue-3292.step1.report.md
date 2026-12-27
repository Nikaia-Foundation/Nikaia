Result: done
Files: benches/brc/brc.nika benches/brc/brc.sh benches/brc/human/humans.sh tests/compiler/tests/bench_brc_tsv.nika tests/compiler/tests/bench_brc_tsv.stdout benches/brc/README.md benches/brc/human/build.sh benches/brc/human/fetch.sh benches/brc/human/automataia/README.md benches/brc/naive.nika benches/brc/fast.nika benches/brc/fast-unsafe.nika benches/brc/scan.nika docs/measuring.md crates/nikaia/tests/common/mod.rs scripts/perfgate.nika
Commit: benches/brc: brc.nika counts 1BRC in place of brc.sh and humans.sh, and prints history rows with --tsv
Body: benches/brc/brc.nika replaces brc.sh and human/humans.sh (both deleted): the same table (builds, output agreement, callgrind counts, tokens, the human-written Rust and C++ rows), and with `--tsv [--rust-from FILE] [--dry-run]` the rows of the daily history, `brc UNITS PROGRAM instructions mispredicted`, whole-run totals: the four Nikaia programs (1brc.nika, naive.nika, fast.nika, fast-unsafe.nika, optimized, one core), the Rust programs (naive, ai1, ai2) and the human ones (human-beowolx, human-sheplu, human-automataia-v20, human-automataia-v16, human-lehuyduc), at 1 and 16 codegen units; rows FILE holds are taken, not counted, and the humans are built only when one is missing. Items 1 and 2 of the issue in one commit, since the table needs both. References to the two scripts point at brc.nika. Test bench_brc_tsv (dry-run, with and without --rust-from).
Part: #3292
Tests: target/fast/nikaia test --both-settings --project tests/compiler --filter bench_brc_tsv ok; real run `brc.nika -- 20000 --tsv` gave 24 rows, every output agreeing; `brc.nika -- 20000` printed the whole table in the README's columns
Gate: green
Changelog: benches/brc/brc.nika replaces brc.sh and human/humans.sh; `--tsv` prints 1BRC's rows of the benchmark history
Reviewed: b12e3bd2ed7fdf45db98aef5c96759cc5f4626aa4eb9241cd0b7a94b2147ddab
Pushed: local e405e8bef41430588914b581092693192bbefeb6
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
