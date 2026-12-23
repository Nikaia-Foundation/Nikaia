1. **Most time:** build cycles. Four in all: the first `lower-std` hit a parse error, one fix added a clone that needed another cycle, and one was killed when the session ended. Finding the cause took only about 10 turns.
2. **Looked up:** the AST variant is `Pattern::Fold`. The checker is `check_defaults_fold` in `check_defaults.nika`, the emitter `emit_fold` in `emit_fold.nika`, and `Text`'s `From` impls are in `crates/unsafe/task-block/src/text.rs`. I also needed how an ordinary `fold` lowers a text init (`String::from`). The issue's "suspected text_tiers" sent me there first.
3. **Checks:** the issue's probes on the new binary and on `$NIKAIA_OLD`, the new test plus three grammar fold tests, the fixpoint check, clippy on nikaia-std with the compiler feature, and pre-push. None was wasted. The one wasted cycle came from the `.clone()` lint, which I could have foreseen.
4. **One change:** builder.md could tell me to run `$NIKAIA_OLD lower-std` alone after every `.nika` edit before starting the background cycle. The facts already say so, but the cycle template hides it, and doing it would have caught the parse error in seconds.
5. **The issue:**
   - `wrong I7`: the suspected cause, the text tiers of the fold's accumulator, was false. The cause was `check_defaults_fold` typing the accumulator as the init's view, and `emit_fold` passing the init through as `|| "q"`.
   - `knowledge: Checker and views | an ordinary Iter::fold makes a text literal init owned (String::from) through emit_core_argument; a grammar fold goes through emit_fold, which did not.`
6. **Traps for the next builder:**
   - `Fact: Lowering and lower-std | a struct literal inside an if condition (if acc == Ty::Named { ... } {) is a parse error in a tools .nika; bind it with a match first.`
   - `Fact: Lowering and lower-std | .clone() on a lowered &str view leaks rustc's noop_method_call warning into the user's output; copy the reference instead.`
   - `Fact: Probes | scripts/probe.nika --file refuses a file outside the checkout; run target/fast/nikaia run F.nika from the scratchpad directory instead.`
7. **Same work area:** `Fact: none`
