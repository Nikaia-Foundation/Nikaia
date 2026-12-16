1. **Most time:** the two `lower-std` runs (about 5½ minutes with the old binary) and the build. Next was working out which qualified std types are valid but have no `[type.]` key, so the new refusal would not reject real types.
2. **Looked up:** where NK1135 is raised (`types.nika`, `written_at_the_boundary`, `known_names`); that `std.contracts` has only 78 `[type.]` entries; that `html::Raw` is known only through its `fn` keys; that the compiler answers `meta::Field` itself (ADR-grammar-typed-read-v2 D4).
3. **Checks run:** issue probe and neighbour probes on the old binary, two `lower-std` runs plus fixpoint, build, new test (`--both-settings`, plus the fails-before run), 9 touched test programs, a check of every qualified std type written in the repo, pre-push. Wasted: the dependency-type test loop (no test matched, so it ran nothing).
4. **One change:** the issue's probe should include one neighbour shape (`net::Bogus`). One run of it would have shown at once that the guessed cause was false.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, "the std type table names types the runtime lacks", is false. `types.nika` `written_at_the_boundary` skips every name containing `::`.
   - `knowledge: Probes | a qualified std type is checked only against the [type.] keys of std.contracts plus the compiler's own special cases, so a name std lacks is best probed with a made-up one (net::Bogus).`
6. Fact: Core | `nikaia test --bless` does not create the expected-output file of a new test program; `touch NAME.stderr` (or `.stdout`) first, then bless.
   Fact: Lowering and lower-std | `known_names` in `types.nika` is built from `library.types` keys only, so a std type that has only `fn` keys (`html::Raw`) or no key at all (`task::Deadline`, `meta::Field`) is missing from it.
7. Fact: none
