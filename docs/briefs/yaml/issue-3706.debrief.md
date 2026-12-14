1. **What cost the most:** deciding how to bisect without building an old compiler (the rules forbid a second `target/`). The answer was to build today's generated Rust against older runtime crates (a hybrid build). The hybrid builds themselves took 2–5 minutes each. Reading the hot-loop assembly and its per-instruction cost needed a small throwaway callgrind parser.
2. **What I looked up:** how `bench.nika` builds and measures (opt 3 + LTO, the `RUSTFLAGS` checks switch, the size of the scalars input). Also that a program build compiles `nikaia-std` and task-block from the working tree, and where `Text::push` lives (`crates/unsafe/task-block/src/text.rs`). The issue could have named these.
3. **Checks:**
   - Run: the real-pipeline measurement (HEAD, then with the fix), five hybrid builds (one control, three runtimes, one fix variant), task-block's `text` unit tests, the new test with both settings, fmt, the build, clippy and pre-push.
   - Wasted: the first per-instruction parser attempts (I got the callgrind file format wrong twice), and the HEAD-runtime control hybrid, which only repeated the real-pipeline figure.
4. **One change:** builder.md or the facts should say that a runtime-only cost regression can be bisected by rebuilding a program's generated Rust against `git archive` copies of `crates/`. No old compiler is needed.
5. **What the issue lacked:**
   - broke I5: the 86.85 M "before" figure came from a run whose build settings weren't named, and it is 0.1 M off the figure measured the same way (86.75 M).
   - rules-gap: a cost issue has no rule asking it to name the program build command and settings that reproduce its figure.
   - knowledge: Measuring | a program build compiles `nikaia-std` and task-block from the checkout's sources, so a runtime change is measured without rebuilding the compiler.
6. Fact: Measuring | To A/B a runtime change, copy a program build's `target/nikaia/build` and `gen/*.rs`, point `nikaia-std` at a `git archive C crates Cargo.toml Cargo.lock` copy with C's winnow-grammar rev, and `cargo build` with `RUSTFLAGS='-C overflow-checks=off'`; no old compiler is needed.
   Fact: Measuring | `callgrind_annotate` cannot show per-instruction counts without source; a `--dump-instr=yes` file uses `positions: instr line`, so each cost line is `addr line cost`, and `cfn=(N) name` lines also define names.
7. Fact: yaml events bench | The hot spot is the bench's own `escaped` loop (`lines::{closure#0}`, 55 % of the instructions on scalars), which inlines task-block `Text::push`.
   Fact: yaml events bench | Instructions on scalars, checks off, opt 3 + LTO, 2026-12-13: runtime of d9e348a50^ 86.75 M, d9e348a50 93.24 M, HEAD 1af9413cd 92.17 M, with the fix 9322f478 90.35 M.
   Fact: yaml events bench | The remaining 2 instructions per character are LLVM block layout in `escaped`'s loop; I suspect the length field's new offset in the text's buffer (16, was 0), unconfirmed.
