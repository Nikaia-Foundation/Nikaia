1. **What cost the most:** splicing the large new `brc_table` into `tools/bench-history.nika`. `nikaia fmt` moved the line numbers between steps, so one splice failed its assertion. Next was the 254 s run at 200 000 rows. On its first try it refused an absolute `--rust-from` path.
2. **What I looked up:**
   - The source of Table 1's values: `website/fast/against-tuned-rust.html`.
   - How the workflow caches rows: `bench-history.yml` line 171 sends every row not matching `.nika\t` to `rust-brc.tsv`.
   - The variant tests in bench-history: `is_nikaia`/`is_rust`, and `panel` drawing only `units-1`/`units-16`.

   The brief could have named all three.
3. **Checks:**
   - Ran: `nikaia check` and `fmt` on both scripts; the tests `bench_brc_tsv*`, `bench_history_page`, `_append` and `_marks`; `pre-push.nika`; one real run of 200 000 rows.
   - None was wasted. The real run was the only check that exercised the v3 and `safe()` builds.
4. **One change:** have the brief name the cache line in the workflow, and say that a new row kind has to be taken from `--rust-from` too.
5. **What the issue lacked:**
   - `knowledge: Core | fs::read_to_string with fs::Root::Dir(".") refuses an absolute path ("the name leaves the root it was given").`
   - `broke I3`: the issue does not say that the workflow's `rust-brc.tsv` cache must also hold the size rows and the `16-v3` rows. Without them every run rebuilds the human programs.
   - `wrong I5`: Table 1 lists ai1's UTF-8 check as "no", but ai1.rs:116 calls `from_utf8` once per name.
6. **Traps:**
   - `Fact: Core | Assigning an if-expression of local string literals to a String field draws NK1105; assign each literal in its own statement.`
   - `Fact: Core | Splice a file by its markers, never by line numbers: nikaia fmt moves them.`
7. **For the next builder in this area (1BRC benchmark, CI and caches):**
   - `Fact: CI and caches | benches/brc/brc.nika --tsv writes the rows that tools/bench-history.nika reads; the workflow caches every row not matching .nika\t into rust-brc.tsv and passes it back with --rust-from (relative path only).`
   - `Fact: CI and caches | brc.nika -- 200000 --tsv, Nikaia and Rust programs only (human rows taken from --rust-from): 254 s, exit 0, 2026-12-10, on 24f6f0495 plus the uncommitted changes later committed as 8bd98046 and 4c2780ac.`
   - `Fact: CI and caches | instructions per row in that run, 16 units at x86-64 / x86-64-v3: fast.nika 105.8/100.2, fast.nika@safe 157.1/150.1, ai2 158.0/143.2; 1brc.nika 164.8 at x86-64 (2026-12-10, commits 8bd98046 and 4c2780ac).`
