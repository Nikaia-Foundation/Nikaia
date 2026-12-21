1. **Most turns:** the measurements. I retyped `small.yaml` by hand from `bench.nika` and got `\\"` wrong where it should have been `\"`. The baseline was a parse error at 5.28M Ir, and I spent turns treating that as a regression until load printed `error`. The load base also needed HEAD's std sources put back for about 4 minutes, because `nikaia build` compiles std from the checkout.
2. **Looked up:** who calls `handle()` (block_on at entry and every round, `read_all`). That only Read batches and stdin go to the worker threads. Which tests pin `rt::start` (`it/runtime.rs`, `lowering_costs.rs`). Where task-block checks the budget (`next`, `whole`, `within`). That `benches/taskblock` mirrors task-block in its own source and does not link the crate.
3. **Checks:**
   - Useful: callgrind on events and load, before and after. The new test run against HEAD's `worker.rs`. The tests named in the brief, the task-block unit tests, clippy and pre-push.
   - Wasted: `taskblock.sh`, which cannot see this change. `cargo test -p nikaia-std --lib rt::` and `block::`, which ran 0 tests. Running the new test with the "old" binary, which uses the checkout's std, so it was not old at all.
4. **One change:** give the exact bench run as a script with the input files it writes (`bench.nika --write-inputs DIR`), plus one line saying that std always comes from the checkout. An A/B base needs HEAD sources, or a stored base binary.
5. **What the issue lacked:**
   - `knowledge: Core | nikaia build and nikaia test compile nikaia-std from the checkout even with target/bins/<sha>/nikaia, so an old-binary run is not an old-std run.`
   - `wrong I5`: "about 55k" was an estimate. The change removes 50.4k on events and 54.9k on load, because the first file read still builds the runtime (5.6k).
   - `wrong I7`: "the dynamic symbols are bound at start" points at BIND_NOW. But 86 of the 88 bindings are GLOB_DAT from rustc's `-Z plt=no`, so lazy binding would barely help.
   - `knowledge: Performance | benches/taskblock mirrors task-block in its own source and does not link it, so it cannot show a change to crates/unsafe/task-block.`
6. **Traps for the next builder:**
   - `Fact: Performance | Extract benches/yaml inputs by running bench.nika, never by retyping the Nikaia string: its escapes (\\\") differ from the YAML.`
   - `Fact: Core | To test a std runtime change against HEAD, put HEAD's copy of your own file back for one run (cp aside, git show HEAD:f > f, restore); target/bins does not give an old std.`
7. **Performance figures (2026-12-07):**
   - `Fact: Performance | events small (benches/yaml, checks off, callgrind): 672,354 Ir at a4eb0bd22, 621,975 at f14e7ecd; load small 795,346 to 740,423.`
   - `Fact: Performance | At f14e7ecd, _dl_relocate_object is 154.5k of events small's 622k Ir (lookup 111k): 86 GLOB_DAT relocations from rustc -Z plt=no; the remedy (plt=yes plus lazy binding, or a static link) has no decision yet.`
   - `Fact: Performance | Startup cost lives in rt/mod.rs Runtime::build, rt/worker.rs Workers, block.rs for_main, and task-block Block::deciding/settle.`
