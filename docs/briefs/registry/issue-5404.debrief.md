1. **Most turns:** about a dozen small probes to find out whether any form lets the rules be written once. Rebuilding the probes on one line for the report added a stray `}`, and that cost a fix and a rerun.
2. **Looked up:** the `members` syntax (`g_members`), how types and values reach copied rules (`grammar_types.nika`, `emit_members_rules`), ADR-grammar-variants-v1 D1, ADR-grammar-syntax-v1 D12, and the recursion in the `Toml` grammar.
3. **Checks:** the issue's probe, the shape probes and both report probes, rerun as extracted from the report. Wasted: one probe with my own syntax slip (`(; lax…)`). No build, test, clippy or pre-push was run, since nothing changed.
4. **One change:** where an issue says "stop if the grammar cannot say that", have the brief order that one probe first and name the syntax rule to read. This run would then have ended much sooner.
5. **The issue lacked:**
   - `broke I6`: item 2 rests on a form `members` does not have, passing a choice to its value rule.
   - `broke I9`: item 2 does not say that skipping needs key forms `Toml` lacks: headers more than two levels below the open table, and dotted keys (read in the source, not probed).
   - `knowledge: Core | The value rule of members takes only NAME[_] and unknown: only a bare rule name, so neither can be given a value or a second type.`
6. **Traps:**
   - `Fact: Core | A second type parameter on the value rule of members is left unbound in nested structs: it compiles, and match M::kind silently takes its else arm.`
   - `Fact: Core | A grammar rule called with more types than it declares is accepted and the surplus dropped, so a passing probe does not show that the type arrived.`
   - `Fact: Core | An entry rule's own value is not visible in the rules it calls (NK1117); pass it on as a rule value.`
7. **Same work area (new topic, Grammars and members):**
   - `Fact: Grammars and members | Key files: g_members in parser_grammar.nika, grammar_types_members and grammar_types_pattern in grammar_types.nika, emit_members_rules in emit_grammar.nika, and packages/toml/src/main.nika.`
   - `Fact: Grammars and members | On a struct without nested structs, choosing members with or without unknown: Skip works by a rule value and by a second type (2026-12-27, ff306086bf); only the way through Value[_] is missing.`
   - `Fact: Grammars and members | No cost was measured; the check is nikaia run on a one-file grammar with one nested struct and an unknown key in it.`
