1. **Most time:** the build cycle (old binary's `lower-std`, build, new binary's `lower-std`), about 10 minutes, and then a second build to check the fixpoint. I lost a few turns finding where `block::Text` is defined, which turned out not to matter.
2. **Looked up:** the existing `contains` route (`text_in_lists` in `check_core_method.nika`, `nikaia_std::list::contains`, the emitter's branch in `emit_core_calls.nika`), and what Part I 4.5 says `binary_search` returns. The issue could have pointed to `contains` as the twin that already works.
3. **Checks:** the issue's probe, a lowered probe matrix (6 shapes), the new test on `$NIKAIA_OLD` and on the new build, three sibling `binary_search` tests, the fixpoint, fmt, clippy and pre-push. Wasted: two greps for `Text`, and a `tail --pid` wait I should not have run.
4. **One change:** a defect issue about a std method on a list of text should name the method's working twin and the fact that carries it. Here that is `text_in_lists` and `contains`, which would have saved about 8 turns.
5. **What the issue lacked or got wrong:**
   - `wrong I5`: it expected the probe to print 1, but the list holds "b" twice; the spec allows any equal position, and Rust answers 2.
   - `wrong I7`: it suspected the emitter's argument code (`emit_core_args`/`emit_core_calls`); the real gap was in the checker, which recorded only `contains` in `text_in_lists`.
   - `knowledge: Checker and views | text_in_lists marks a list of text searched for a text, and only contains used it until #2389.`
6. Fact: Checker and views | A `std` method on `Vec[String]` that takes `ref T` gets a `&str` key while the list lowers to `Vec<&'static str>` or `Vec<Text>`, so it must go through `text_in_lists` and compare as text, as `contains` and `binary_search` do.
   Fact: Probes | A probe of `binary_search` needs keys without duplicates: Rust answers any equal position (2 for `["a","b","b"]`), and Part I 4.5 allows it.
7. Fact: none
