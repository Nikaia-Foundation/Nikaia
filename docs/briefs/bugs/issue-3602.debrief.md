1. **Most turns:** working out how far the decision reaches. It took about 8 turns to trace the keep from the lowered action through `tether::Keep::put` (which needs `'static`) to winnow-grammar's state codegen and `ParseContext`. That is how I found that no action can hold a `&'a Keep` without a winnow-grammar change.
2. **Looked up:** where the winnow-grammar checkout is, how `state T;` and `StateOf` are generated (`codegen/mod.rs:631`), the `Keep` API in `crates/unsafe/tether`, `either_text::put_either`, and how `state LineBreaks` is emitted in `emit_grammar.nika`. The brief could have named the macro's state limit and that `Keep::put` needs `Any`.
3. **Checks run:** the issue probe on HEAD, `nikaia lower` of the probe, the #3406 test lowered for comparison, and two function twins. None were wasted: each one narrowed the cause. I ran no build, which was right.
4. **One change:** a decision that threads something through generated grammar code should check first that the grammar engine can carry it. Here, can a rule's state carry the input lifetime? Without that check, the issue is filed `ready` when it actually waits on an external pull request.
5. **What the issue lacked:**
   - `wrong I7`: the decision says "the same body in a plain function already runs since 5ad1aae6b". That holds only for a struct literal of owned text. A struct made by a call with a field that is sometimes owned, sometimes a view (the action's `d:doc`) gives NK1343 in a function too.
   - `rules-gap`: no rule asks a decision that needs a winnow-grammar change to name that dependency, which here waits for the owner's merge.
   - `knowledge: Lowering and lower-std | tether::Keep::put/put_viewed need Any ('static), so a struct holding EitherText<'a> or other views cannot be kept whole; only owned parts (put_either) can.`
6. Traps the next builder will meet:
   - Fact: Lowering and lower-std | winnow-grammar actions see only `_state` (a `ParseContext<__WgS>` bounded by `state T;`) and `input`; nothing in either outlives the input lifetime `'a`, and `state T<'a>;` fails because the macro's `__UserState` accessor trait has no lifetime (codegen/mod.rs:631, rev 9562bd0).
   - Fact: Core | A report with nothing committed leaves out the `Fixes:` line; my report wrote `Fixes: none`, which the rules forbid.
7. Facts for the work area:
   - Fact: Grammar lowering | Key files: `emit_grammar.nika` (state at ~731, action prelude ~1097, `ParseContext::with_state` at ~1604), `crates/unsafe/tether/src/lib.rs` (`Keep`), `crates/nikaia-std/src/either_text.rs` (`put_either`), winnow-grammar `winnow-grammar-macros/src/codegen/mod.rs`.
   - Fact: Grammar lowering | The #3602 probe gives NK1343 at 17:3 on HEAD d15624003 (2026-12-19); `nikaia check --tethers` plans no keep for grammar actions.
