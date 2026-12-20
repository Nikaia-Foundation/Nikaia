1. **Most turns:** finding the cause. The issue suspected `check_takes.nika`, and that was wrong. The fault was in `text_tiers.nika`: `element_word` and the `For` binding gave no `from` to a loop over an element of a nested list. After the first fix, a separate false NK1103 in `check_texts_text_for` cost a second build cycle.
2. **Looked up:** I had to find ADR-282 D29 (`still_into` demoting the source) and D4 (where text literals are built), how `element_word`/`seen` paths work, and the TierLocal layout. A pointer to `text_tiers.nika` as the place that decides a String position's tier (for NK1102 against rustc's NK1343) would have saved the most.
3. **Checks run:** probes x1–x7 on the old and new binaries, two cycles to the lower-std fixpoint, the two new tests with `--both-settings`, the `it` filters (121 passed), `cargo fmt` and pre-push. Wasted: a scratch `nikaia fmt` of copies, which differed only in tabs against spaces, and one stray polling loop.
4. **One change:** in builder-facts, map each NK code to its deciding pass, e.g. NK1102 for text tiers is `text_tiers.nika` D29, not the checker's take checks.
5. **What the issue lacked:**
   - `wrong I7`: the issue suspected `check_takes.nika`; the cause is `text_tiers.nika` `element_word` and the For binding.
   - `knowledge: Core | the old binary already refused a nested text literal kept as Vec[Vec[String]] with NK1103 (check_texts went one list level deep)`.
6. Facts for the next builder:
   - `Fact: Lowering | a new top-level fn in compiler/*.nika shares one namespace with every other module (list_element clashed with check_consts, NK1148), so grep the name across compiler/ first.`
   - `Fact: Core | a pub fn in a tests/compiler test needs `sync` or it draws a never-pauses note into the .stderr, and print adds no newline to the .stdout.`
7. Facts for the same work area:
   - `Fact: Text tiers | key files are text_tiers.nika (element_word, tier_let, the For handler in tier_statement) and check_texts.nika (check_texts_text_for); probe with `target/fast/nikaia check FILE`; measured nothing (2026-11-22, 69ecbb1f).`
