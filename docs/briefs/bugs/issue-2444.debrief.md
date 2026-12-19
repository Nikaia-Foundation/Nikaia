1. **What cost the most.** The single build cycle, about 10 minutes, since a `keeps.nika` change re-lowers std. The second biggest cost was following the issue's suspected cause (`emit_arg_lent_params`). Varying the shape (struct parameter, `return 0`, `return site.1.len()`) moved it to `keeps.nika` in a few probes.
2. **What I looked up.** That a tuple index is `Expr::Field` with the name `"0"`. Where `KeepsBody.fields` is built (`keeps_uses_of`). That `block::Text` is what `String` lowers to under the block setting.
3. **Checks.**
   - Run: the probes on `$NIKAIA_OLD`, one cycle, the new test with `--both-settings`, `tests/compiler --filter tuple` and `--filter keep`, `it keeps::`, clippy on nikaia-std, pre-push.
   - Wasted: none really. The grep for a `Deref for Text` led nowhere.
4. **One change.** builder.md could say: "when the issue's quoted lowering (`|a0| first(*a0)`) is not what `nikaia lower` shows today, distrust the suspected function and vary the shape first".
5. **What the issue lacked.**
   - `wrong I7`: it suspected `emit_arg_lent_params` case 2, but no closure was written at all. The cause was in `keeps.nika` `keeps_uses_of`: a tuple parameter had no field table, so `return site.0` kept the tuple.
   - `wrong I5`: the quoted output (`first(*a0)`, E0507) did not match today's lowering. The probe mixed two defects: the keep pass, and how the literal strings get their text type.
   - `rules-gap`: no rule asks a probe to keep to one cause. Here the literal strings brought in a second, separate defect.
6. Traps the next builder will meet:
   - Fact: Probes | A probe of a named function value over a list of text should build its strings with a `fn make` and `push_str`: string literals in a list literal are lowered as `&'static str` and add a second, separate rustc mismatch.
   - Fact: Lowering and lower-std | `keeps.nika` reads a parameter's parts through `context.fields` (built in `keeps_uses_of`), and a parameter with no entry there is kept whatever is returned; tuple parts are fields named `"0"`, `"1"`, … since f290348a.
7. Fact: none
   - My brief named no topic section, and I measured no figures.
