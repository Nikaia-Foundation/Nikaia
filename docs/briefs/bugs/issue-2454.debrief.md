1. **Most cost:** each uncached `lower-std` of an archive copy takes several minutes. Narrowing the trigger meant one copy per variant: the node-shift runs with K=1, 3, 4 and 5, then variants a, b and c. Reading the checker's flow code to guess at a cause also took turns: `check_core_flow_arm`, `parts_lent`, `lent_bindings`.
2. **Looked up:** that parsed node ids restart from 0 in every file (`parser/mod.rs`, ADR-340/383). That a match arm's `ref` comes from `facts.lent_bindings[id_of(arm.body)]`, written in `emit_core_match.nika`. The `NIKAIA_LOWER_CACHE_SALT` plus `--sysroot` recipe for an uncached reference run. Which per-file sets are keyed by `id_of(expr)`.
3. **Checks:** the HEAD copy against the issue-form copy (needed). The K-node shift copies: four runs that only ruled out a plain id shift, where one or two would have done. The a/b/c variants: the most useful, and they should have come first. No compiler build, no tests.
4. **Change:** for a lowering defect that comes from moving source around, the brief should say to bisect the source form first: split the triggering edit into its parts, one uncached copy each, in one background batch. Only then read the checker. A short recipe in builder.md for the uncached copy run would also help.
5. **What the issue lacked:**
   - `rules-gap`: the issue gives the whole triggering arm, not the smallest shape. The single shape is `return state.facts.pos_texts.get(local.id)?.clone()`.
   - `knowledge: Lowering | a match arm is lowered with ref only when lent_bindings holds that name under id_of(arm.body), and these ids are unique only within one file`.
   - `rules-gap`: the issue names no command for the uncached reproduction, so I had to work out the salt-and-sysroot recipe.
6. **Traps:**
   - `Fact: Lowering | lower-std caches per file, so a reference run of an edited copy needs NIKAIA_LOWER_CACHE_SALT=<fresh> and --sysroot COPY/crates, else it reports the cached result`
   - `Fact: Core | a traced second compiler build doesn't fit: target/fast is 7.6G with about 8.6G free (2026-11-22, f846e4420), so bisect with uncached lower-std copies instead`
7. **Same work area:**
   - `Fact: Lowering | an uncached lower-std of one edited check_core_places.nika copy took several minutes per run (2026-11-22, f846e4420, binary target/fast/nikaia)`
   - `Fact: Lowering | #2454 trigger, measured 2026-11-22 on f846e4420: \`return state.facts.pos_texts.get(local.id)?.clone()\` drops ref in check_core_index_of; \`.get() ?? return null\` then \`.clone()\` keeps it`
