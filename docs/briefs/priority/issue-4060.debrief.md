1. **Most time:** working out which instructions each count landed on, without debug info. `callgrind_annotate` only gives per-function totals, so I wrote a parser for `--dump-instr` output and matched its addresses against `objdump`. My first version misread the two position columns. The Miri check also cost a full rerun: the nightly `miri` component was missing.
2. **Looked up:** how to write a project manifest with `[build.x86_64-linux]`, through `syntax.nika`. How to count a "before" against HEAD's crates (`NIKAIA_SYSROOT`, a fact that is in Core but easy to miss). That task-block sits outside the root workspace (`exclude = ["crates/unsafe"]`). The README's table listing every `unsafe`. Where the tally is read (`allocations`, `usage`, `Entered`).
3. **Checks:** callgrind on both probes and the scrubber (needed); `check-unsafe-crates.sh` twice (the first run was wasted, it ran on code I was still changing); 16 program-test filters, twice (the first pass was partly wasted for the same reason); compiler build, `cargo fmt --check`, pre-push. The compiler build was probably wasted: the compiler does not link task-block's changed paths.
4. **One change:** builder.md should say that a cost issue in `crates/unsafe/*` needs no compiler build and no `lower-std`: rebuilding the probe with `nikaia build` picks up the crate. It should also say to run Miri once, at the end.
5. **What the issue lacked:**
   - `broke I5`: the scrubber's 2,000-line input was neither named nor attached, so its before figure could not be reproduced.
   - `wrong I7`: the suspected cause (the order of the arms) was a small part. The stack frame, the hashed filter and the tally update at every turn's end cost more.
   - `knowledge: Measuring | callgrind's per-instruction counts on a project build need --dump-instr=yes plus a parser of the compressed positions, because the binary has no line tables.`
6. **Traps the next builder will meet:**
   - `Fact: Core | scripts/check-unsafe-crates.sh needs nightly's miri and rust-src components (rustup component add --toolchain nightly miri rust-src), and without them it fails after the stable steps.`
   - `Fact: Core | Running cargo inside crates/unsafe/task-block rewrites its Cargo.lock (hashbrown 0.17.1 dropped); never commit that.`
7. **For the next builder in this area:**
   - `Fact: Measuring | A task-block change is measured by rebuilding the probe project (nikaia build, opt-level 3, lto) and running callgrind with NIKAIA_RUNTIME_CONFIG set to io-method = "blocking"; the compiler needs no rebuild.`
   - `Fact: Measuring | The issue-4060 probes (2026-12-18, after 86433b858): probe 1 72,442,605 Ir (free 5, turn end 9 per iteration), probe 2 124,436,526 Ir (free 10).`
   - `Fact: Measuring | nikaia-log-scrubber 4ddda98 on 2,000 seeded combined-log lines: 372,339,280 Ir at 8771ce101, 336,595,927 at 86433b858 (2026-12-18).`
