1. **Cost:** two build cycles for a one-function change to `text_tiers.nika`. The first took 13m49s; I didn't time the second. The second was needed because my first rule refused `catch { d }` with `d` a parameter, and I probed handler shapes only after building.
2. **Looked up:** `owned_catches` in `check_core_flow.nika` (the checker already copies the guarded view, ADR-text-representation-v2 D4, #2353), the `TryCatch` arm of `tier_expr` in `text_tiers.nika`, and ADR-tether-v1 D27.
3. **Checks:** probes on the old and new binary, `nikaia test` filters catch/text/view, `it` filters, clippy, fmt, the `lower-std` fixpoint, pre-push and the commit dry run. Wasted: the first test and `it` round, because my `grep -i fail | head -30` matched test names and cut the output. I ran it all again. My first probe set also had syntax errors (`97u8`, `b.text()?`).
4. **One change:** builder.md should say that a change to a tier or type rule gets its *still accepted* shapes (parameter, field, `let`, call, literal, `if`) run on the old binary before the first build. That would have saved one cycle.
5. **Issue:**
   - `rules-gap`: it named no neighbouring shapes that already work and must stay accepted (`catch { d }`).
   - `knowledge: Lowering | A catch whose handler gives a String already copies the guarded view (owned_catches), so its value is owned text.`
6. **Traps:**
   - `Fact: Core | Write nikaia test output to a log and grep '\.\.\. ' without 'ok'; grep -i fail matches test names, and head hides the result.`
   - `Fact: Lowering | In text_tiers.nika a parameter's bare name has owned kinds while the checker types it as a view, so only_own_text alone does not prove made text.`
   - `Fact: Probes | Text_push_is_inlined_* failed once with "the settings disagree" while probes compiled beside it, then passed four runs (2026-12-24, 8d205fbc); cause unknown, so rerun it alone.`
7. **Next builder (text tiers):**
   - `Fact: Text tiers | Key files: text_tiers.nika (tier_expr, kinds), check_core_flow.nika (owned_catches), emit_core_flow.nika (catch arms), buffers.nika and tether.nika (keeps); nikaia lower F.nika shows the chosen tier.`
   - `Fact: Text tiers | A cycle after a text_tiers.nika change took 13m49s (2026-12-24, on e873d9ae plus the change).`
   - `Fact: Text tiers | Still NK1343 at 8d205fbc: a mixed String result bound by let and pushed into a mut parameter's list, and a view of a Bytes parameter pushed there.`
