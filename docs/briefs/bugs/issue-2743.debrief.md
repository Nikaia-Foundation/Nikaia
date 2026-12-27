1. **Most cost:** the interruption, and then a second re-lower and rebuild cycle. Pre-push's adr-refs check refused the archived `ADR-025` citation, which I had copied from the issue's own text.
2. **Looked up:** that ADR-025 is archived and maps to ADR-loop-failure-v1 (D1 keeps its number, per `docs/history/adr/README.md`). Also the shape of an existing failing-walk test (`a_catch_around_a_bound_failing_walk_opens_its_set.nika`), so I could write a probe that parses.
3. **Checks run:**
   - Useful:
     - both new tests, once on the unfixed binary (both failed) and after the fix (both pass at `--both-settings`)
     - the three neighbouring failing-walk tests
     - the `lower-std` fixpoint
     - pre-push
   - Wasted: one test call with a positional name. `nikaia test` takes `--filter`, not a bare name.
4. **One change:** the brief should translate archived ADR numbers in the issue text into their live records, or builder.md should say to grep the ADR index before citing an ADR in a comment.
5. **What the issue lacked:**
   - `wrong I5`: the issue's probe does not parse as written.
   - `wrong I2`: the issue cites ADR-025 D1, which is archived; the live record is ADR-loop-failure-v1 D1.
   - `knowledge: Lowering | a failing walk is an iterator of Result<T, Thrown<E>>; an end that returns one value has to be shunted through map_while into a held failure, and a step that fails over such a walk passes the walk's failure on through From::from`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test runs one program with --filter NAME (repeatable), not a positional name.`
   - `Fact: Core | pre-push adr-refs refuses archived ADR numbers (ADR-025 and the like); cite the live record from docs/history/adr/README.md.`
   - `Fact: Lowering | wrapping a block expression in parentheses draws rustc's unused_parens warning; ::core::convert::identity({...}) avoids it.`
7. **Work area:** no topic section was named. `Fact: none`
