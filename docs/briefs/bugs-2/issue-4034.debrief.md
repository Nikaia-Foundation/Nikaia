1. **Most time:** the detour, not the alias. The first draft of the walk drew NK1102 on a `match` over a `for mut` element, so I fixed that compiler defect first. It took two of the four build cycles, 7 to 9 minutes each. Reading every pass that takes a pattern's path came next.
2. **Looked up:** where pattern paths are read (checker, emitter, `throws.nika`, `text_tiers.nika`), that `one_variant.nika` rewrites patterns right after parsing, and ADR-views-v5 D23/D25/D28.
3. **Checks:** four cycles, clippy twice, pre-push with expectations (1006 tests), and the touched test groups on both settings. Wasted: the first `for mut` cycle, because I had not read `lent_lets`; an `it` run filtered to 27 tests, since no Rust source changed by hand; and several probes with wrong syntax.
4. **One change:** have the brief say "for a name or alias defect, first look for a pass right after parsing that can resolve it once".
5. **The issue lacked:**
   - `wrong I7`: it suspected only `emit_core_match.nika`; the checker's closed-set check and `fatal_named` missed the alias too.
   - `broke I7`: no other forms were run (caught error, closed set, dependency alias).
   - `knowledge: Lowering and lower-std | one_variant.nika walks every expression right after parsing and is the place to normalise a pattern's path.`
6. **Traps:**
   - `Fact: Lowering and lower-std | A pattern's module alias is resolved in ov_unalias (one_variant.nika), so later passes must not unalias a pattern's path again.`
   - `Fact: Lowering and lower-std | A for mut element's name is in lent_lets, so a checker rule that asks lent_here or a_lent_let takes it for a read-only view.`
   - `Fact: Probes | nikaia test --bless wrote no .stderr for a new refusal test until an empty .stderr file stood beside it.`
7. `Fact: none`
