1. **Most turns:** finding the real cause of the trim refusal. After I taught `given_cut_source` the trims, it still failed with NK1104. The cause was not the lowering: `text_tiers.nika` typed the grown `let` as a view. Tracing that took several probe and build cycles. A wrong `--bless-stderr` on the first try cost one more round.
2. **Looked up:** I had to find out myself that `text_tiers.nika` decides, separately from the checker, whether a `let` holds a view or its own text. I also had to find where the NK1102 "you're passing a view" message is built: the text is assembled through `spoken_in`, so grepping for a phrase finds nothing. The brief could have given both: "a new given form also needs `text_tiers.nika` and `keeps.nika`/`views.nika`", and "NK1102 is raised at check_arguments.nika:~774".
3. **Checks:** build, the `lower-std` fixpoint, the new tests against the old binary (both failed there, as they should), `--both-settings` with filters, `it text_tiers:: views_handed_back::`, `cargo fmt` and pre-push. The wasted one was the first `--both-settings` run: 18 false "settings disagree" failures, and I re-ran all 18 to clear them.
4. **One change:** builder.md should say that when a `--both-settings` run reports "settings disagree" and the binary did not change, you re-run only those tests once before you investigate.
5. **What the issue lacked:**
   - `wrong I7`: the issue blamed the cut's lowering for NK1343. For the trims, the cause was the text tiers pass typing the grown `let` as a view.
   - `knowledge: Lowering | a new form of given cut must be known to given_cut_source, text_tiers.nika (TierWalk.grown), keeps.nika and views.nika, else it is typed as a view (NK1104/NK1343).`
   - `broke I5`: the item "a cut pushed into an owned slot" came with no probe or refusal code. It is NK1102 today, raised in check_arguments.nika.
6. **Traps:**
   - `Fact: Lowering | text_tiers.nika decides view versus owned text for each let, separately from the checker; a checker-only change to given cuts still gives NK1104.`
   - `Fact: Core | NK refusal messages are built with spoken_in/f-strings, so grep for the NK code or a short fragment, not the full sentence.`
