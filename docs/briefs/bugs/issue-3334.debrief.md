1. **What cost the most:** three `lower-std` and build cycles of about 10 minutes each. Two of them came from cases I found only after the first build: an open `Shared` number handed to a lent `String`/`Vec`/`Bytes` parameter, and `no_integer_is` missing `Bytes`. My `sleep` waits also hit the 600 s tool timeout once.
2. **What I looked up that the brief could have given:**
   - where the `Shared::deref` contract lives (`std.contracts:4208`);
   - `seen_through` and `fits_through_deref` (`check_fallible.nika`);
   - the hull-deref rule in `the_compiler_writes_the_reference` (ADR-views-v4 D4);
   - the copy-out rule for a view of a copying word (ADR-233 D4, `copied_args`);
   - `an_open_hull` and `an_integer_named`.
3. **Checks run:**
   - Useful: old-binary runs of the new test (proof it fails before) and of the refusal probe (NK1343 before), the per-type probe loop, the `--both-settings` filters (shared, lent, open, view_of, copies, hull), the fixpoint md5 check, `pre-push`.
   - Wasted: the first refusal probe, written without `throws` and with a `println` format string, so it gave NK2605/NK1101 instead of the case; one fixpoint build that changed nothing.
4. **The change that would have saved the most:** the probe matrix should list, for any "value X handed to parameter Y" bug, the parameter kinds to try before the first build: copy type, lent struct, `String`, `Bytes`, `Vec`, float, plus an open-number literal. That would have avoided two cycles.
5. **What the issue lacked:**
   - `broke I7`: the issue named no suspected cause. The cause was `named_fits`, which refuses a view `ref T` for a plain copy type.
   - `knowledge: Core | an open-number hull (Shared(3)) derefs to an unknown type, which fits every parameter, so a lent parameter of the wrong type ends in rustc NK1343 unless the open hull is checked first.`
6. **Traps for the next builder:**
   - `Fact: Core | state.no_integer_is lists the types no number is and misses Bytes; to ask "is this an integer parameter", use an_integer_named(ty) != null.`
   - `Fact: Core | a probe main that calls println needs throws, and println takes one argument (no "{}" format), else NK2605/NK1101 hide the case under test.`
7. **For the next builder in this area:**
   - `Fact: Views and hulls | copying a value out of a Shared to a parameter is in check_arguments.nika (the #3334 block before ADR-233 D4); lending through a hull is in check_references.nika the_compiler_writes_the_reference; both read seen_through (check_fallible.nika). Commit 1c587cc2, 2026-12-09.`
   - `Fact: Views and hulls | a Shared field argument peek(s.c) is still refused with NK1102, because the copy-out only applies to a plain variable. Probe run 2026-12-09 on a HEAD build of 1c587cc2.`
