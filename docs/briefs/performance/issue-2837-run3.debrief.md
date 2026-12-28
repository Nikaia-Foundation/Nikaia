1. **Most cost: the bootstrap of a new ledger key.** The old binary embeds `std.contracts` at build time and panics on the unknown key `twin_of`. It also refuses the new attribute with NK1135. Three build cycles failed before I saw that the first lower needs the keys and attributes stripped and a build beforehand. The sequence that worked was strip, build, lower, build, restore, build, lower.
2. **Looked up:**
   - Where the ledger is read, written and inferred: `ledger.nika`, `ledger_text.nika`, `ledger_items.nika`.
   - How std-only refusals are dropped: `check_access_inside_std`.
   - Where the twin name lists sit: `emit_call_consuming_twin`, `check_core_method_consumes`.
   - The emitter's access to `world.library`.
   - Nikaia's in-place map update: `for (k, mut v) in m`.
   - That `Receiver?` cannot be cloned (NK1125).
3. **Checks that counted:**
   - Probes on the old binary, which also gave the fails-before result.
   - The probe matrix for each NK1235 shape.
   - The bigint and tethers tests run with `--both-settings`.
   - The `it contracts::` test, clippy, pre-push.
   - Grepping the lowered Rust for `add_own`.

   **Wasted:** three lower/build cycles that hit the bootstrap panic, and one background `sleep`.
4. **One change:** builder.md, *Lowering*, should say that adding a ledger key or a language attribute that std uses needs a staged bootstrap, and give the order.
5. **What the issue lacked:**
   - `rules-gap`: the issue did not say that a new `std.contracts` key breaks the running binary's embedded ledger. No rule asks an issue to name its bootstrap order.
   - `knowledge: Lowering | the compiler embeds std.contracts at build time, so a key it does not yet read panics in every command, fmt and lower-std included, until a binary built without the key lowers the reader.`
6. **Facts for the next builder:**
   - `Fact: Lowering | A new ledger key or std attribute bootstraps as: strip it, build, lower-std, build, restore, build, lower-std, build; the old binary panics on "unknown key" or refuses the attribute.`
   - `Fact: Lowering | Optional fields such as a Receiver? are not cloned (NK1125); store what you need, e.g. receiver != null.`
   - `Fact: Lowering | A ledger contract field derived when the ledger is read (FnContract.twin) must be cleared in the_shipped_std_ledger_agrees_with_its_nikaia_sources, as by_value is.`
7. **Work area: Ledger and bounds proofs.**
   - `Fact: Ledger and bounds proofs | Key files: ledger.nika (read, function_key, ledger_twins_linked), ledger_text.nika (function_text), ledger_items.nika (inferred std entries), with crates/nikaia/tests/it/contracts.rs comparing shipped and inferred entries (commit bf3d91b7, 2026-12-05).`
   - `Fact: Ledger and bounds proofs | A compiler body change re-lowers its file and rewrites nikaia.proofs (here 8 lines), which goes into the same commit (bf3d91b7, 2026-12-05).`
