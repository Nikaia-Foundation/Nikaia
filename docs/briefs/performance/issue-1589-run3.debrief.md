1. **Most turns:** the old binary's keeps inference. When my checker code called a helper with `context`, or wrote `(context.types.get(name) ?? "") == "String"`, it began marking `indexes` as kept (NK2105) in files I hadn't touched. I spent many turns bisecting that before I dropped the type check. Second was the trim form's result tier in text_tiers.nika, which I left open.
2. **Looked up:** the three passes a new let-form must touch together: `keeps.nika` `uses_in`, the result sources (`rsrc`) in `views.nika`, and `text_tiers` result tiers. I also looked up how `CheckFacts` carries a fact to the emitter, and that `nikaia test --bless` needs an existing `.stderr` file.
3. **Checks run:** probes a–i on both binaries, the two new tests `--both-settings` plus the old binary, filters `cut`/`changed`/`grow`/`keep`, clippy, `cargo fmt`, pre-push, and the lower-std fixpoint. Wasted: `nikaia fmt --check` and `fmt` on scratch copies. `--check` names even unchanged files. On a copy outside the project, `fmt` indents with tabs.
4. **Best change to builder.md:** "A new let-form or statement-form must be taught to keeps.nika, the result sources (`rsrc`) in views.nika and text_tiers.nika together; probe a keep parameter, a lent parameter and an owned local."
5. **What the issue lacked:**
   - `rules-gap`: the issue named no probe for a view of the source still live after the give (`let head = line[..m]` before the changed cut). That shape crashes with NK1343 on both binaries.
   - `knowledge: Lowering | a let that changes a binding's ownership must be taught to keeps.nika, the result sources (rsrc) in views.nika and text_tiers.nika, or NK1334, NK2302 or NK1104 fire`.
   - `broke I7`: step 3's NK1343 cause was not marked; it is the trim form's tier in text_tiers, not the cut itself.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia test --bless records a refused program only when a .stderr file already exists; create an empty one first.`
   - `Fact: Core | nikaia fmt --check names every file, changed or not, and fmt on a copy outside a project indents with tabs; trust pre-push's cargo fmt instead.`
   - `Fact: Lowering | in a file that writes keep once, a lent parameter whose text is given away draws NK2302, not a copy; outside such a file it is copied.`
