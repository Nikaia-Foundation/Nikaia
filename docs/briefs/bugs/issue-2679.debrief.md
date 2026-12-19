1. **Most cost:** finding the cause. The issue pointed at `check_binds.nika`, but the real decision is made earlier, in the text-tier pass. It took about ten probe variants (temporary vs. named source, `line.trim()`, `pair.1`, the tuple let) and `nikaia lower` showing `let mut trigger: &str` before I looked at `text_tiers.nika` (10842 lines).
2. **Looked up:**
   - That ADR-282 text tiers decide whether a declared `String` lowers to `&str`, and that the checker only refuses with NK1105 once the tier stays owned.
   - The `unkept` mark (#2182) in `tier_let` / `unkept_root` / `views_a_temporary`.
3. **Checks run:**
   - Probe matrix on the old binary.
   - One build cycle with no lowered churn after the second `lower-std`.
   - The new test on `$NIKAIA_OLD` (NK1343) and on the fixed binary.
   - Filtered `tests/compiler` with `--both-settings` (375 passed).
   - pre-push, then the commit dry run.
   
   Wasted: the first `probe.nika --file` attempt, refused for a path outside the working directory. A few extra parameter-rooted variants added nothing.
4. **Biggest saving:** a line in builder-facts: "NK1343 'cannot return value referencing temporary' on a declared `String` means the text-tier pass chose `&str`. Run `nikaia lower` and look in `text_tiers.nika`, not the checker."
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (`check_binds.nika` `tuple_let`/`a_tuple_part_is_lent`) was false. The cause was `text_tiers.nika` `tier_let`, whose tuple-part branch never set `unkept`.
   - `knowledge: Lowering | a declared String lowered as &str comes from text_tiers.nika; nikaia lower shows the tier.`
6. Facts for the next builder:
   - `Fact: Core | NK1343 from rustc "referencing temporary value" on code the checker passed usually means text_tiers.nika gave a declared String a view tier; check with nikaia lower, then look for a missing unkept/views_a_temporary mark.`
   - `Fact: Core | scripts/probe.nika --file refuses scratchpad paths outside the working directory; run target/fast/nikaia check/run on the file instead.`
7. Facts for the same work area:
   - `Fact: Text tiers | tier_let in crates/nikaia-std/src/compiler/text_tiers.nika binds single names (unkept at about line 3372) and tuple parts (the branch after it) separately; a fix to one usually needs the other (2026-11-29, ed74cc24).`
   - `Fact: Text tiers | a one-function change to text_tiers.nika cost one cycle with no lowered churn beyond lowered/text_tiers.rs and LOWERED_DIGEST (2026-11-29, ed74cc24).`
