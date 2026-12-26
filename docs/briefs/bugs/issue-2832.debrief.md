1. **Most turns or time:** the second cause. After the `pub` fix, the probe failed again with a rustc "mismatched types". I had to find that `std.contracts` gives `compare` a by-value `other` while the emitter lends it, and that this ledger can't record a lent by-value parameter. Two build cycles of about 10 minutes each.
2. **Looked up:** where the Eq/Ord/Hash impl is emitted (`emit_item.nika`, the `PartialOrd` string) and how `pub` is decided (`owner_bridged` in `emit_function.nika`). Also that the `bigint` part of `std.contracts` is derived from `bigint.nika` and checked by `contracts::the_shipped_std_ledger_agrees_with_its_nikaia_sources`.
3. **Checks run:** the probe on `$NIKAIA_OLD`, the cycle twice, the new test, the ledger-agreement test, four related test filters, clippy, fmt, pre-push. **Wasted:** the first new-binary test run, because I built before probing the argument-passing shape.
4. **Change that would save the most:** a builder.md line: "after a visibility fix, run the probe once before anything else; it may only uncover the next rustc error".
5. **What the issue lacked:**
   - `broke I7`: it named the emitter only as `suspected`, and missed the second cause, the by-value `compare` in `std.contracts`.
   - `knowledge: Lowering and lower-std | a std module in Nikaia that lends a by-value parameter needs `ref` in its source, because std.contracts has no by_value column (#2706).`
6. **Traps the next builder will meet:**
   - `Fact: Lowering and lower-std | making a lowered tools method pub can trip clippy::should_implement_trait (eq, hash); it goes into the tools allow list in lib.rs.`
   - `Fact: Checker and views | std callers read std.contracts only, so a std .nika method's by-value parameter that the emitter lends is passed by value at the call (rustc mismatched types): write it as `ref`.`
7. **Work area:** `Fact: none`
