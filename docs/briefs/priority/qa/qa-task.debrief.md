1. **Time:** little overall. Most went on reading `qa-input.txt`, which was too large to show at once and mostly `drive.nika` warnings that had nothing to do with the red step.
2. **Lookups:** only whether 123bc6774b was already on HEAD and after the checked merge ef94dfeb; the input listed it as unpushed but did not say it fixed the red step.
3. **Checks:** one, `range_spelling::` at e873d9ae22 (6 passed). None wasted.
4. **One change:** the driver should rerun the red test at HEAD before starting a QA agent, or list the commits added since the checked merge.
5. **What the brief lacked:** `rules-gap`: no rule asks the input to say that HEAD had moved past the checked commit.
6. `Fact: Core | A QA input's red step may already be fixed by a commit after the checked merge, so check git log <checked sha>..HEAD and rerun the failing test before reading anything else.`
7. `Fact: none`
