1. **Most cost:** getting a patched winnow-grammar into a Nikaia build. A project's `.cargo/config` is not read, so I needed a private CARGO_HOME, plus a baseline patched to a clean copy. The second cost was my first codegen attempt (zero-padded copy). It saved only 3.6 a row and added mispredictions, so it needed disassembly and two redesigns.
2. **Lookups the brief could have handed me:**
   - where the run is generated (`winnow-grammar-macros/src/codegen/fixed.rs`, `fixed_run`);
   - ADR 24 §8–§8d;
   - that brc.sh's safe build is `SAFE=...:off`, while an empty `optimization` is the optimized build;
   - how to build 1brc.nika against a local winnow-grammar.
3. **Checks run:**
   - winnow-grammar tests and clippy, each of my 1brc measurements, and the disassembly were all useful.
   - Wasted: two "safe" measurements built with an empty `optimization`, which is the optimized build.
   - Wasted: the full compare-perf.sh, which filled the shared disk.
4. **One change that would save the most:** a builder-facts line on testing a dependency change in a Nikaia build (private CARGO_HOME with `[patch]`, and a baseline patched to a clean copy).
5. **What the issue lacked:**
   - wrong I7: the cause is the per-element `get(at)` of the §8 indexed run, not the `rt` combinators.
   - wrong I5: "at least 8 a row" is not reachable. The line had 7 tests, one has to stay, and that came to 6.8.
   - broke I9: the PR and push to winnow-grammar need GitHub.
   - knowledge: Core | compare-perf.sh builds four release trees in /tmp, about 5 GB, more than the shared disk has free.
6. Traps the next builder will meet:
   - Fact: Core | `nikaia build` runs cargo from `where_tools_start()`, so a project `.cargo/config.toml` `[patch]` is ignored; use `CARGO_HOME=<dir>` whose config.toml holds the patch and links to ~/.cargo/registry, git and bin.
   - Fact: Core | a build of patched winnow-grammar rebuilds std from source, so measure the baseline patched to a clean checkout too.
   - Fact: Core | in `nikaia.toml` an empty `optimization` is the optimized build; the safe build is `remove-bounds-checks:off,remove-overflow-checks:off,skip-free-at-exit:off`.
7. What the next builder in this area needs first:
   - Fact: Performance (1brc) | `examples/1brc.nika` at 16 units, 1 M rows, user-pool=1, callgrind: optimized 199.9 and safe 202.9 instructions a row on winnow-grammar 43857535; 193.1 and 196.1 with the patch `docs/briefs/performance/issue-3343.winnow.patch` (2026-12-06, winnow-grammar bcb8e5b).
   - Fact: Performance (1brc) | the run of the 1brc line is generated in `winnow-grammar-macros/src/codegen/fixed.rs` (`fixed_run`, `indexed`, `Fixed::width`); read `objdump` of the hot block together with callgrind `--dump-instr=yes` (2026-12-06, bcb8e5b).
