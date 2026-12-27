1. **Most cost:** finding out that the fix already existed. It was under a different issue number (#3208), so my first `--grep='3229'` found nothing; only grepping `ADR-370` turned up 44c1df413. After that, the cost was working out how perfgate sets up an n-body project so I could rebuild it by hand (the generated toml, `runtime.toml`, the trust keys for fast.nika).
2. **Lookups the brief could have handed me:** the perfgate project template (opt-level 3, 1 codegen unit, blocking io); which program is "fast.nika" (`benches/brc/fast.nika`) and which function holds its hint (`slot_of`); and that #3208 is where the loop-callee work lives.
3. **Checks run:** three n-body builds plus callgrind (none / always / never), useful. Two fast builds, a grep for `inline(always)`, useful. Two `nikaia test --filter` runs, cheap but redundant (the driver had already run them). Wasted: `nikaia lower` on fast.nika, which exits 1 on NK1308 without a `[trust]` project.
4. **One change:** the driver should check `git log --grep` for the ADR or commit an issue's comments name (here 0bc1be508 / ADR-370 D2) and list later commits touching the same rule in the brief. "Already fixed by X" would then have been one line.
5. **What the issue lacked:**
   - `broke I9`: *Done when* is an arm64 CI count that no builder can produce.
   - `wrong I7`: the last comment says the issue waits for an owner criterion, but 44c1df413 had already chosen one (nested loops).
   - `rules-gap`: no rule makes a commit that fixes an issue's cause under another issue name both numbers (44c1df413 says only `Part of #3208`).
6. **Facts for the next builder:**
   - Fact: Core | A fix can land under a sibling issue's number; also run `git log -400 --oneline --grep='<ADR or rule named in the issue>'`, not only `--grep='#N'`.
   - Fact: Measuring | `nikaia lower` on `benches/brc/fast.nika` exits 1 (NK1308); build it as a project with `[trust] args = true, files = true` in `nikaia.toml`.
7. **For the next builder in this area:**
   - Fact: Measuring | To count a game bench by hand, copy perfgate's project: `nikaia.toml` with `[build.x86_64-linux] opt-level = 3, codegen-units = 1, incremental = false`, `runtime.toml` `io-method = "blocking"`, then `NIKAIA_RUNTIME_CONFIG=... valgrind --tool=callgrind target/nikaia/bin/perf 200000`.
   - Fact: Measuring | n-body x86_64 callgrind, 200 000 steps, 2026-12-05 at 5dbc5405e: no hint 102,459,187; `@inline(always)` on `advance` 134,861,422; `@inline(never)` 105,661,724.
   - Fact: Measuring | ADR-370 D2's loop-callee rule is `emit_holes_loop_callees` / `emit_holes_loop_block` in `crates/nikaia-std/src/compiler/emit_holes.nika`; since 44c1df413 it hints only bodies with loop depth 1, and fast.nika's `slot_of` keeps `#[inline(always)]`.
