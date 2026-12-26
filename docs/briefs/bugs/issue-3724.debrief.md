1. **Most cost:** finding the cause across the checker and the view inference. It took two traces: the `lent_here` gate in `check_core_a_lent_place_given_away`, and the rule in `text_tiers.nika` `hb_fn` that makes a nullable result a view only for `self`. After that, a false refusal that only pre-push's expectations step caught (`Seen[i64]` from a lock read) cost one more rebuild cycle.
2. **Looked up:** that `Seen[T]` stamps a value read out of a lock, and that `Ty::unseen()` peels it (ADR-281 D26). Also that the existing NK1131 path (#738, Part I 5.3) was the right model for the decision, and that `.clone()` on a type parameter needs a `T: Clone` bound (NK1126 without one).
3. **Checks run:** the probe matrix on the old binary (useful: it found the owned-local and mixed-return shapes), two build cycles, `nikaia test --known`, `--both-settings --filter`, and pre-push three times. Wasted: the first pre-push run's output was too long to read in one go, so it took an extra run to find which expectation was red.
4. **Change that would save the most:** have builder.md say to run pre-push's `expectations` step, or the tests of every refusal the change adds, right after the first build. A new refusal is only checked against the 985 test programs there, and lower-std over std never reads a value out of a lock.
5. **What the issue lacked:**
   - `knowledge: Lowering | a nullable result -> T? is made a view only when every root is self (text_tiers.nika hb_fn, 59ba121ff), so -> T works where -> T? moves out of a borrow.`
   - The issue said "refused by the checker or print 2" without choosing between them: `rules-gap`. It was settled by the existing `xs.first()` NK1131.
6. Traps the next builder will meet:
   - Fact: Core | A type the checker computes for a value read out of a lock is `Seen[T]`; call `.unseen()` before asking whether it copies, or a copying `i64` is judged as not copying.
   - Fact: Core | A new refusal in the checker can pass lower-std over the whole tree and still refuse a test program; pre-push's expectations step (985 programs) is the cheapest place that catches it.
7. Fact: none
