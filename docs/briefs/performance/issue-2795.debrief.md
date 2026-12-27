1. **Most turns:** building a faithful harness for the hand prototypes. That meant a Cargo workspace around a copy of the lowered `bigint.rs`, feature flags for each variant, a num-bigint reference, and a memcheck-trace parser for counting allocations. Two smaller costs: `nikaia build --release` does not exist, and gawk is missing, so `allocs.awk` had to be rewritten for mawk.
2. **Looked up:**
   - how to set opt-level for a project (the `[build.x86_64-linux]` table in `nikaia.toml`, copied from `benches/game`);
   - that BigInt digits lower to the task_block `List`, whose grows end in `__rust_realloc`;
   - ADR-text-reuse-1 D4 and #1589's `replaced_last_uses` machinery, the existing template for way 3;
   - the recursive-enum syntax;
   - that tree boxes live in the task block, not malloc.
3. **Checks run:** `nikaia test --filter`, pre-push, callgrind and the memcheck trace for each variant, the output diff against Machin, and the `Vec.reserve` probe. Wasted: one lra memcheck run from the wrong directory, and my first allocation figures for the tree probe, which were moot because its boxes never reach malloc.
4. **One change:** a builder-facts line on how to count a program's lowered Rust under prototype edits: copy `nikaia lower` output into a scratch Cargo crate with `--offline` and the repo's `Cargo.lock`, and use `io-method = "blocking"` via `NIKAIA_RUNTIME_CONFIG`.
5. **What the issue lacked:**
   - #577's own text, items 1 and 2: `broke I3`, the issue rests on another issue's items without quoting them.
   - Saying that `Vec.reserve` / `with_capacity` are missing (NK1171), when "reserve only" is one of the variants asked for: `rules-gap`.
   - Pointing at ADR-text-reuse-1 D4 / #1589 as the existing last-use reuse: `knowledge: Lowering | dead-source reuse for text replace is built as the replaced_last_uses fact in check_takes.nika, the template for any last-use reuse`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia build has no --release; set opt-level under [build.x86_64-linux] in the project's nikaia.toml.`
   - `Fact: Core | the container has mawk, not gawk: no match(s, re, arr).`
   - `Fact: Lowering | recursive enum boxes are allocated by task_block::Block::give_chained in the task block, not by malloc, so a malloc trace does not see them.`
   - `Fact: Core | Vec has no reserve or with_capacity in Nikaia (NK1171, HEAD 1c580ed6b, 2026-11-23).`
7. **For the next builder in this area:**
   - `Fact: Performance | pidigits 2000 digits, lowered Rust in a scratch cargo harness, callgrind blocking: as now 2,020.5 M Ir; reserve everywhere 1,598.4 M; way 2 + reserve 1,479.8 M; way 3 alone 1,968.9 M; num-bigint 1,629.5 M (2026-11-23, 1c580ed6b).`
   - `Fact: Performance | nikaia-built pidigits 2000: 1,982.2 M Ir, allocator+memcpy+glue 30.8 %, 141,464 fresh allocs + 672,688 grows (2026-11-23, 1c580ed6b).`
   - `Fact: Performance | a by-value wrap over a 10^5-node tree costs 23.6 M Ir, of which give_chained 9.5 M and box drop 5.0 M (2026-11-23, 1c580ed6b).`
   - `Fact: Performance | test tests/compiler/tests/perf_bigint_spigot.nika (commit 9099442e) is the probe; measure with valgrind --tool=callgrind under NIKAIA_RUNTIME_CONFIG with io-method = "blocking".`
