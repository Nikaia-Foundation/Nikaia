1. **What cost the most:** about 12 turns went on the plain `t: String` field. It drew NK2302, and I traced that refusal through `keeps.nika` and `text_tiers.nika` before I tried the `text::Cursor` field that the previous run's comment had hinted at. After that, the 7-minute `lower-std` cycle and re-applying my edits once `nikaia fmt` had rewritten the whole file.
2. **What I looked up:** ADR-text-positions-v3 D4, D6 and D8 (moving a position by bytes, the Cursor, cuts at proven positions) and ADR-views-v5 D5. I also had to learn that `packages/json` is lowered into `crates/nikaia-compiler/src/lowered/json/`, so a change there needs `lower-std`. The brief could have handed me all of these.
3. **Checks:** useful were the json package tests, the two compiler tests that use json, the new test's run against HEAD's lowered file, the game-bench callgrind, `pre-push` and the `lower-std` fixpoint. Wasted were the first full game-bench run (I only needed the binary), `where.nika` (it crashed), and `nikaia fmt` on the package file.
4. **One change:** when the brief or the issue comment names the planned form ("cut through text positions, Reader holds a `text::Cursor`"), the brief should spell it out, so the builder does not rediscover the plain-field refusal.
5. **What the issue lacked:**
   - `rules-gap`: the comment that unblocked the issue named the two closed defects but not the intended `Reader` shape (a `text::Cursor` field).
   - `knowledge: Lowering and lower-std | a change to packages/json/src/*.nika changes lowered/json/ and needs the lower-std cycle and its fixpoint.`
6. **Traps:**
   - `Fact: Core | nikaia fmt on packages/json/src/main.nika rewrites the whole file (spaces to tabs), so format it in a commit of its own or leave package files unformatted; pre-push's fmt step stays green either way.`
   - `Fact: Probes | NK2302 "keeps X, but X is not marked keep" is raised only in files that write keep at least once, so a probe needs some keep parameter to show it.`
   - `Fact: Core | scripts/where.nika -- NKnnnn stops with NotText on a test's binary .stdin file; grep crates/nikaia-compiler/src/*.nika for the code instead.`
7. **Next builder in this area:**
   - `Fact: Measuring | json-small is 544,639 Ir at 22880c0e9 and was 552,589 at a195635b6 (2026-12-15, callgrind of target/game-bench/bin/json-small-safe.x86-64-v3 with NIKAIA_RUNTIME_CONFIG=target/game-bench/io-blocking.toml); serde_json is 527,665.`
   - `Fact: Measuring | after 22880c0e9 the json cut is 14,905 Ir inclusive, and from_utf8 (1,430) is the remaining check, made once when stdin is read (2026-12-15).`
