1. **Cost:** waiting on two full cycles (`lower-std`, build, `lower-std`). The second was needed only because I saw late that a returned `if` was named `…` in the message. A new `.stderr` that `--bless` doesn't create cost one more test round.
2. **Looked up:** how the emitter writes a `let`'s type (`emit_stmt_annotation` in `emit_stmt.nika`), how a checker fact reaches the emitter (`CheckFacts`), and the text of ADR-c-boundary-v2 D16-D18.
3. **Checks:** 12 one-shape probes on the old binary, more on the new one, `--filter a_c_` and `a_c_owned` at both settings, clippy, and pre-push with 1035 expectations. Wasted: the first `a_c_` run (missing `.stderr`), a build in the fixpoint check that changed nothing, and a `match` probe written with `_` instead of `else`.
4. **One change:** say in `builder.md` that a new refusal test needs an empty `.stderr` before `nikaia test --bless`.
5. **Issue:**
   - `wrong I7`: "only the check is in the way" is false for `let other: Vec[u8] = bytes`, where the emitter wrote `List<u8>` over the owner type (NK1343).
   - `rules-gap`: it did not say that the check skipped `if` bodies, so `return other` or an assignment there was NK1343.
   - `knowledge: Checker and views | A checker fact for the emitter is a field of CheckFacts in check_facts.nika, declared and initialised there, with no Rust adapter needed for a BTreeSet[i64].`
6. **Traps:**
   - `Fact: Tests and the gate | nikaia test --bless records a new refusal test only when its .stderr already exists, so create it empty first; otherwise the test just reports FAILED.`
   - `Fact: Checker and views | visited_in_block yields expressions, so an if's branches are not visited as blocks: a statement check must descend into Expr::If, Expr::Block and Expr::Unsafe itself.`
7. **Same area:**
   - `Fact: C boundary | Lists C hands back (released by) are followed by the check_handed_c_* functions in check_handed.nika, and their owner type __NikaiaOwned_NAME is written by emit_item_extern_owned in emit_item.nika.`
   - `Fact: C boundary | The tests are nikaia test --both-settings --project tests/compiler --filter a_c_owned: 9 passed on 2026-12-24 at 0d9b2aa0.`
   - `Fact: C boundary | An if or match mixing a C-owned list and a Nikaia list is still NK1343 (2026-12-24, 0d9b2aa0), while ?? own works because its fallback is written own.into().`
