1. **Most time:** the timing runs. Three `--both-settings` runs before the change, then two after, took about 5 minutes of test time. Measuring the steps of one pre-push run took two calls, because the `rm` guard refused `$slot/*`. Planning was cheap: the script was short.
2. **Lookups the brief could have handed me:** the test had already been split twice since the issue was filed (into `pre_push_lowered` and `pre_push_derived`). I found that only through `git log` on the test files. I also had to read the original five-case version from the commit that added the digest check.
3. **Checks run:**
   - The pre-push tests with both settings, before and after the change, on `$NIKAIA_OLD`.
   - A per-step timing of pre-push in a temporary repository.
   - `pre-push.nika` itself, plus the commit dry run.

   None were wasted. Two things were missing: a cold-cache measurement, which is what CI sees, and any CI confirmation.
4. **One change:** the brief could list the commits on the issue's files made after the issue was filed (`git log --since=<issue date> -- <files the issue names>`). That shows a stale description at once.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue to be checked against HEAD when later commits change its subject. The issue says `pre_push_generated` runs pre-push five times; at HEAD it ran two, after two splits that the issue doesn't mention.
   - `knowledge: Core | A test that needs only some checks of pre-push.nika passes --only NAME,NAME; adr-refs (a nested nikaia run, about 7.5 s warm) dominates a whole run.`
   - The CI time per run is only an estimate (about 100 s). No run ID or job log was given, so I couldn't measure the cold cost.
6. Facts for the next builder:
   - `Fact: Scripts | A test that runs scripts/pre-push.nika should pass "--", "--only", "<checks>" so it doesn't pay for fmt and adr-refs in every run (#2901).`
   - `Fact: Core | rm -rf $var/* is refused by the tool guard; write "${var:?}"/*.`
7. Facts for this work area:
   - `Fact: CI and caches | pre-push run in the test's temporary repository, warm (2026-12-02, HEAD 5d52e0e92): whole run 12.5 s, adr-refs 7.5 s, cargo fmt 1.6 s, checkout-index 0.6 s, badges + bump 0.2 s.`
   - `Fact: CI and caches | nikaia test --both-settings --filter pre_push_generated: 53.7 s after d6f6323f; before it, the three split programs took 156.6 s (2026-12-02, local, $NIKAIA_OLD).`
   - `Fact: CI and caches | Not measured: the cold-cache cost on a CI runner. Read the compiler shard's job log after the push to confirm pre_push_generated is well under 300 s.`
