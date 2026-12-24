1. **Most turns or time:** the two full build cycles (about 15 to 25 minutes each). The second was needed only because the stream test showed that a `catch` arm naming one of several errors refused that error's own methods (NK1171), a separate checker defect. Slips in my own tests came next: a label inside a sequence, `println` in a helper without `throws`, a struct named `Full`.
2. **Looked up:** where the lowering builds a `ParseError` (`emit_grammar.nika`, `emit_core_leaves.nika`, `std/src/grammar.rs`), how the engine marks literals, labels and guard texts, and how `commit.nika` treats `LOWERED_DIGEST`.
3. **Checks:** the four new programs on the new and old compiler; filters `parse_error`, `grammar`, `catch`, `error`; `it` `parse_error::` and `grammar_lowering`; clippy, warnings, pre-push. Wasted: `--lib` unit tests of both crates (0 tests each), a first clippy run whose output I cut with `head`, two probes with syntax slips, and one refused commit.
4. **One change:** have the builder run the issue's *Done when* programs as probes, with existing methods in place of the new ones, before the first build. That would have shown the `catch` arm defect and saved a cycle.
5. **Issue lacked:**
   - `wrong I5`: `bool` is listed as a built-in to test, but a Nikaia grammar has none (NK1171).
   - `wrong I5`: `reason()` is promised for a guard, but the engine reports a guard's text as an expectation, and the Limits exclude an engine change.
   - `knowledge: Grammars | The engine writes a literal in backticks and a name bare in ParseError.expected, and a guard's text looks the same as a label.`
6. **Traps:**
   - `Fact: Lowering | A commit with any file under lowered/ must list lowered.rs too; commit.nika then writes the digest of the staged set itself, so two commits can share it.`
   - `Fact: Grammars | A # label goes on a rule or a whole alternative, not on an element inside a sequence.`
   - `Fact: Core | Do not name a test's own type Full: the lowering imports a trait of that name and the build fails with NK1343 (2026-12-24, 62cbbea938).`
7. **Next builder in this area:**
   - `Fact: Grammars | ParseError is written in crates/nikaia-std/src/runtime/parse_error.nika; grammar::failed in src/grammar.rs hands the engine's fields through (89cb1827, 2026-12-24).`
   - `Fact: Grammars | nikaia test --both-settings --project tests/compiler --filter grammar runs 154 passing tests (2026-12-24, tree of 89cb1827).`
