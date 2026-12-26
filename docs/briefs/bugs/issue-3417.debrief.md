1. **Most turns:** the long test runs. I ran 19 existing tests one by one, then 4 more, plus pre-push expectations (about 5 min). The second-largest cost was finding where the String/Text retype broke std's own construction sites in tasks.rs, io.rs, foreign.rs and supervision.rs. Each site needed `.into()`.
2. **Looked up:**
   - how contract fields with defaults work (ADR-331 D5);
   - where field privacy is checked (`check_access.nika`, `field_is_reachable`) and how std's own files get past it (`std_helpers_reached`);
   - that the emitter boxes variant payloads only for the program's own types (`boxed_members`, `emit_call_boxed_variant`);
   - that program text lowers to `crate::block::Text`.

   The brief could have named all four.
3. **Checks:**
   - Useful: the issue probe on HEAD, the old and new lower-std cycle and its fixpoint, the fails-before runs of both new tests, the 19+4 touched tests, clippy, fmt, and pre-push with expectations.
   - Wasted: `cargo test -p nikaia-std --lib`, because std has no unit tests. `--bless` for the `.stderr` also wrote nothing.
4. **Brief change:** state that std records' Rust `String` fields must be `block::Text`, and say how to hide a runtime-only field (non-`pub` contract field with a default, `#[doc(hidden)] pub` in Rust). That would have saved the design search.
5. **What the issue lacked:**
   - `broke I7`: the cause was given without `traced` or `suspected` (private fields or Text mismatch), and the Box half had no cause at all.
   - `rules-gap`: one Found line held two defects (the Text mismatch and the boxed std variant payload). The second needs a decision of its own.
   - `knowledge: Lowering | a program's text literal lowers to crate::block::Text, so a std record field a program fills must be Text in Rust, not String.`
6. Fact: Lowering | A std record a program builds by literal must hold `crate::block::Text` for its String fields, and its runtime-only fields go in std.contracts as non-`pub` with a default (ADR-331 D5), `#[doc(hidden)] pub` in Rust.
   Fact: Core | `nikaia test --bless --filter X` run in tests/compiler may write no `.stderr` for a new refusal test; check that the file exists, else write it from the test's output.
   Fact: Lowering | The emitter boxes enum variant payloads only for the program's own types (`facts.boxed_members`), so a std variant boxed in Rust (`io::IoError::NotText(Box<BadText>)`) cannot be built by a program.
7. Fact: none
