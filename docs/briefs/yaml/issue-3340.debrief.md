1. **Most time:** the full `benches/yaml/bench.nika` run, 17 minutes of wall time. It had to run because the bench dirs and saphyr binaries the issue named (`target/yaml-me2`, `target/yaml-load2`, `target/yaml-bench/rust-off`) were gone. After that, tracing the events scalars rise without any older binary took about 8 turns and settled nothing.
2. **Looked up:** what `bench.nika` takes as arguments and how it builds and compares; the README's earlier figures, and the commit messages that bound the scalars regression (11936c0eb, ea323aa9); which compiler binaries under `target/bins` were available (none old enough).
3. **Checks run:** the full bench; exact callgrind counts on small, suite and scalars; `readelf` import and relocation counts; `pre-push`; `commit.nika --dry-run`. Wasted: lowering an `escaped` probe and reading the diff of task-block's `text.rs` showed nothing, since the fast path of `push` is unchanged.
4. **One change:** a measuring issue's brief should give the exact command that rebuilds its baseline (`NIKAIA=$NIKAIA_OLD nikaia run benches/yaml/bench.nika`, about 17 min) and the commit its "before" figures come from. That would have replaced the scratch dirs and the search for a reference.
5. **What the issue lacked:**
   - `wrong I7`: it said startup is "all of small's gap". After #3337, load small is still 18.6k behind, all of it in ld.so symbol lookups and relocations.
   - `broke I8`: "no case is slower than before" names no reference commit, so a regression that came from other commits is ambiguous against it.
   - `rules-gap`: it named scratch bench dirs under `target/` as if they were durable.
   - Process miss of my own: the brief asked for a comment on #3340 itself. I put a `Comment:` only for #3337 and left #3340's findings in the report fields.
6. **Traps:**
   - `Fact: Measuring | target/yaml-* bench dirs and saphyr binaries do not survive between runs; rebuild them with nikaia run benches/yaml/bench.nika (about 17 min wall at 10 MB).`
   - `Fact: Measuring | A Nikaia binary's small-input count includes ld.so symbol lookups for the runtime's libc imports (91 against saphyr's 63), so compare main's inclusive count before blaming the program.`
7. **For the next builder in this area:**
   - `Fact: Measuring | yaml at ee410d63 (2026-12-13, bench.nika, checks off): events small 618,208 against saphyr-parser 626,242, suite 4,905,256 against 5,303,150; load small 731,419 against saphyr 712,779, suite 5,555,847 against 5,916,838.`
   - `Fact: Measuring | events scalars counted 92,208,565 at ee410d63 (2026-12-13), against 86.85 M after 11936c0eb; 55 % of it is the bench program's lines closure with escaped inlined.`
