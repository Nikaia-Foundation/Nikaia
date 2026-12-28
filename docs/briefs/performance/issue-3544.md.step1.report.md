Result: done
Files: benches/brc/brc.nika tests/compiler/tests/bench_brc_tsv.nika tests/compiler/tests/bench_brc_tsv.stdout tests/compiler/tests/bench_brc_tsv_disagrees.stdout
Commit: brc --tsv counts 16 units at x86-64-v3, the safe() builds and each program's size
Body: `benches/brc/brc.nika -- --tsv` adds case `16-v3` (16 codegen units at x86-64-v3; the human programs at their v3-cu16 builds, Rust ai/naive in one more cargo build), `fast.nika@safe` and `1brc.nika@safe` (the safe() builds, at every case), and one row `brc size size:VARIANT TOKENS UNSAFE_BLOCKS` per program (Nikaia by the toolchain's token count, the Rust and C++ sources likewise, `unsafe` counted outside `//` comments); a foreign program's size row is taken from `--rust-from` like its counts, and a missing one makes it build. bench_brc_tsv shows the rows.
Part: #3544
Pushed: local 8bd98046b3ea3d7f5fc34de995a900890a46798c
Reviewed: e47a3ea2cd49885c3166c5d7f7137816561479b91e89e4fd3774517e6d44b8dd
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
