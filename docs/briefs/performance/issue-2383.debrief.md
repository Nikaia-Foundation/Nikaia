1. **What cost the most:** choosing the workload. A plain `nikaia check crates/nikaia-std/src/compiler/libraries.nika` (the file the builder.md native-build table measures) ran over 8 CPU-minutes and 1.7 GB before I killed it. The perf.baseline rows did the job. Waiting on the three parallel drive.nika callgrind runs (about 10 minutes) came second.
2. **What I looked up:** ADR-327's D10/D12/D16/D17 and #1457 (nested bump regions), `benches/taskblock`'s README, `block::Counting` in task-block's lib.rs, and how perfgate builds a Nikaia project. Where decision papers live I took from the precedent `docs/decision-942-keep-moves.md`, since nothing says so.
3. **Checks:** callgrind on gate, game and drive with glibc, jemalloc, mimalloc and two tunables; DHAT on gate; binary-trees in Nikaia plus Rust controls; pre-push with the file staged. Wasted: the libraries.nika run, and the `tcache_max` variant (it added nothing over `tcache_count`).
4. **One change:** for study issues, the brief should name the measuring workloads (the perf.baseline compile rows plus one program) and where the paper goes (`docs/decision-N-*.md`, committed, plus a `Comment:` on the issue).
5. **What the issue lacked:**
   - `broke I9`: no *To build* list. The *To find out* list served.
   - `wrong I5`: "the compile above" and its `malloc_consolidate` figure of 67 M name no command or commit.
   - `knowledge: Measuring | swapping the allocator with LD_PRELOAD measures it under the unchanged nikaia binary, since Counting forwards to System, which calls malloc.`
6. **Traps the next builder will meet:**
   - Fact: Measuring | `nikaia check libraries.nika` without `--bounds` runs for minutes at 1.7 GB on e9d6d76e0; count the perf.baseline compile rows instead.
   - Fact: Core | crates.io downloads work through the proxy but GitHub archives do not; C source for a probe comes from a `-sys` crate.
7. **For the next builder in this area** (new topic, Memory and allocators):
   - Fact: Memory and allocators | glibc's malloc is 30.1 % of `check --bounds scripts/gate.nika` (1,217.4 M) and 31.1 % of drive.nika (34,791 M), plus 5.5 % in the shims and Counting (2026-12-05, e9d6d76e0).
   - Fact: Memory and allocators | mimalloc 2.1.7 by LD_PRELOAD takes gate −20.3 % and drive −21.9 %; jemalloc −14.0 % and −16.4 % (2026-12-05, e9d6d76e0).
   - Fact: Memory and allocators | binary-trees at depth 14: Nikaia's task block 446.8 M, a Rust bump arena 208.5 M, Rust Box on glibc 812.5 M (2026-12-05, e9d6d76e0); paper in `docs/decision-2383-memory.md`.
