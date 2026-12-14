1. **What cost the most:** tracing where the fact that silences NK1261 would come from. That means following `types_text_by_ref`'s inputs back through `types.rs`, then into `keeps.nika`, `KeepsColumn` and `contracts/mod.rs`. It took about 12 turns. The mixed-form probes, with `ref` on only one of the two functions, cost about 5 more, but they are what showed the false NK1102.
2. **What I looked up that the brief could have handed me:** that NK1261 is fed only by `parsed.text_views` and the ledger, through Rust `types.rs::check`. I also had to find that the keeps result (`KeepsColumn`) stays in Rust, and that its findings only refuse a program, never warn. The earlier runs' reports were useful and easy to find.
3. **Checks:** I checked the binary against HEAD and ran `run` and `--tethers` on the `ref`, owned, mixed and m2–m5 probes. None was wasted. m3 and m5 only narrowed the false NK1102 down to the `??` join, which helped the Found probe.
4. **One change that would have saved the most:** a decision that names where a fix goes should also say which data channel carries the fact, or that the Rust plumbing is approved. Then the builder would not rediscover that the fix "in .nika" cannot get the data it needs.
5. **What the issue lacked:**
   - `wrong I7`: the decision points at `types_text_by_ref`, but whether the `String` form would be kept is known only to keeps inference, and no channel brings it there.
   - `broke I4`: the body's probe is still a fragment (`...`); the runnable probe exists only in a comment.
   - `rules-gap`: no rule asks a decision comment to check that the data its fix needs reaches the place it names.
   - `knowledge: Lowering | a written `ref String` parameter on a callee can make callers keep their owned argument (false NK1102 with a `??` join)`.
6. **Traps for the next builder:**
   - Fact: Core | NK1261 (types.nika `types_text_by_ref`) sees only text_tiers' views and the final ledger, which Rust `types.rs::check` hands in; it cannot ask what keeps inference would decide for another form.
   - Fact: Core | `KeepsColumn.beyond` findings refuse the program in `modules.rs` (`beyond_the_column`), so a warning cannot travel that way.
7. **For the next builder in this area:**
   - Fact: Ledger and bounds proofs | at 90c96a6ef (2026-12-13), `--tethers` on the #3338 probe shows `core_suffix` borrowing `s` with `ref`, and with `String` not borrowing it (`let mut full = s` moves it), which is what draws NK2302.
   - Fact: Ledger and bounds proofs | keeps inference is `keeps.nika` `keeps_infer` (around line 2791). It is called from Rust `contracts/keeps.rs::infer`, and its column is stored in `contracts/mod.rs` `infer_keeps`.
