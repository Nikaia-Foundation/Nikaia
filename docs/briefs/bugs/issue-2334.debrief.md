1. **Most turns:** two regressions my own first fix caused, each found only after a full lower-std/build cycle. `seen.iter().sum()` became NK1343, because the Seen wrapper hid the `summed` fact. `match seen.first() { null => … }` became NK1256, because the result was typed `Seen[i64?]` and not `Seen[i64]?`.
2. **Looked up:**
   - ADR-281 D22–D25.
   - Where the stamp is added: `stamped_through` in `check_places.nika`, called from `check_core_call*.nika`.
   - The method path in `check_core_method_called`.
   - Seen receivers took a separate path (`check_core_call_on_undescribed` unwraps Seen and recurses), so the stamp was dropped there.
   
   The brief named the ADR but not these files or functions.
3. **Checks:**
   - Run: an 18-shape probe matrix on old and new binaries, the related `it`/compiler tests (93 passed), both new tests `--both-settings` and against `$NIKAIA_OLD` (both failed there), fmt, clippy, pre-push, the lower-std fixpoint.
   - Wasted: one build cycle. My first probe matrix lacked `sum` and `match null` on a seen option, so both regressions showed only after that build.
4. **One change:** builder.md's probe-matrix rule should require, for any change to a type wrapper (Seen, a reference, nullable), shapes that read facts off the result: `sum`/`fold`, `match null`, `??`, chained methods.
5. **Issue gaps:**
   - `broke I7`: no traced or suspected cause; the Seen-unwrap-and-recurse path in `check_core_call_on_undescribed` was not named.
   - `knowledge: Lowering | --bless does not create a missing .stderr; write it first with nikaia check FILE 2> FILE.stderr`.
   - The same NK1256 already happened on HEAD for a stamped argument (`match half(k)`). My fix (`stamped_type`) covers it, but the issue did not mention it: `rules-gap`.
6. **Traps:**
   - `Fact: Core | A stamped optional must be typed Seen[T]? (stamp inside the option, check_places.nika stamped_type), never Seen[T?], or match null draws NK1256.`
   - `Fact: Core | Post-call shape checks in check_core_method_called (summed, iterator facts) must run on .unseen() types and restamp at the end, or sum() on a seen iterator draws NK1343.`
7. `Fact: none` (no topic section named; no measurement ordered).
