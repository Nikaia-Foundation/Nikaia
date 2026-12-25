1. **Most time:** the build cycle (`lower-std`, build, `lower-std`), about 10 minutes of waiting, plus the tests. Finding the cause took about 15 turns, most of them reading the 10k-line `text_tiers.nika` to get from `flow_tuple_parts` to `source_of`, then `part_root` and `tier_let`.
2. **Looked up:** that the widening to `EitherText` happens in the text-tier pass, not in the `emit_*` files the issue suspects. Also that `source_of` and `part_root` exist and what each covers, and that `.to_string()` of a view is now NK1301.
3. **Checks:** a shape matrix on the old binary (7 caller shapes, which separated the two causes before any build), one cycle, the new test with `--both-settings`, the `tuple`, `either` and `text_tier` filters, `it text_tiers::`, fmt and pre-push. The `text_tier` filter matched a single test, so it added almost nothing.
4. **One change:** builder.md could say to run the caller-shape matrix (whole, `.clone()`, `[i]`, destructure, field, argument) before reading any code. It found both causes in one call.
5. **Issue:**
   - `wrong I7`: it suspects the emitter and `.to_string()`; the cause is that `flow_tuple_parts` and `tier_let` in `text_tiers.nika` lose the link to the callee's mixed tuple.
   - `broke I5`: the probe's `fn main()` lacks `throws` (NK2605), and its `.to_string()` is now NK1301, so it never reaches rustc.
   - `rules-gap`: no rule asks an issue to list which caller shapes fail and which pass (`push(p)` passes, `push(p.clone())` fails).
6. **Facts:**
   - Fact: Checker and views | A mixed `EitherText` result of a function reaches a caller only through `source_of` and `part_root` in `text_tiers.nika`, so a caller-side rustc mismatch on `EitherText` usually means a read shape (`.clone()`, `[i]`, `let (a, b)`) those helpers do not follow.
   - Fact: Checker and views | `.to_string()` of a text view is now refused as NK1301 before rustc, so an older issue's probe using it must be rerun with the bare view or `.clone()`.
