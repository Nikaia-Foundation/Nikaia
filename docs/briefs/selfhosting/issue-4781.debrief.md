1. **Most cost:** item 3. I built the exact span comparison, saw 4945 files differ, sorted the causes, then restored the file and narrowed it to one direction. Next was working out which patterns pay for the cut.
2. **Lookups the brief could have given:** where the Rust grammar cuts a span (`cut(_span)` in `crates/nikaia/src/parser/mod.rs`), and that the lowering is split over `emit_grammar.nika`, `emit_pattern.nika` and `emit_state.nika`, with the runtime record in `line_breaks.nika`.
3. **Checks:** build and `lower-std` fixpoint, both new tests, filters `same_line`, `par_fold`, `stream`, `grammar`, the corpus comparison, clippy, warnings, pre-push.
   - **Wasted:** a grammar test run refused for `--skip`; two unit-test filters that matched 0 tests; several tries at the regression probe, from wrong syntax.
4. **One change:** have `builder.md` say that an item claiming two outputs become equal is measured before anything is built. Here that would have shown item 3 blocked at the start.
5. **What the issue lacked:**
   - `wrong I7`: it says the Rust grammar cuts a node's span; only some rules do (36 lines cut, about 100 use the raw `_span`).
   - `rules-gap`: no rule asks for a count of today's differences when an item removes an allowance from a comparison.
   - `knowledge: Lowering | The backend skips WS before every sequence element but the first in a lower-case rule, and an absent last element leaves the position after that whitespace.`
6. **Traps:**
   - `Fact: Core | nikaia run refuses a test program inside tests/compiler; copy it outside the project to show that it fails on the unfixed compiler.`
   - `Fact: Core | nikaia test has no --skip, although builder.md names it beside --filter.`
7. **For the next builder in this area:**
   - `Fact: Grammars | Span ends are cut by LineBreaks.skipped and cut in crates/nikaia-std/src/runtime/line_breaks.nika; emit_trails in emit_pattern.nika decides which patterns pay.`
   - `Fact: Grammars | nikaia grammars over all tracked .nika files compares the two compiler grammars: 4957 same, 51 refused by both, 0 differ with the one-directional allowance (2026-12-24, faf96fe3).`
   - `Fact: Grammars | Compared exactly, 4945 files differ, the Rust end later in every first difference (2026-12-24, working tree before faf96fe3).`
   - `Fact: Grammars | LineBreaks.runs keeps runs of abandoned alternatives, so a lexical rule matching the same blanks loses them: [a] instead of [a  ] (2026-12-24, faf96fe3).`
