1. **Most time:** waiting on runs. Two `lower-std --bounds --asserts` runs took about 3.5 min each, plus the build cycle and a 42-test `--both-settings` run. Turns were few. One `check --bounds` on a package file passed the 120 s tool limit and went to the background.
2. **Looked up:** where `proved.log` lives. It is in `docs/briefs/solver/`, but the issue says `bugs/`. I also looked up how the driver measures the figure (`drive_proved` in `scripts/drive.nika`) and how a channel refusal is built (`channel_refusal`). ADR-stream-buffers-v1 sets no limit on a channel's capacity.
3. **Checks:** a bounds report before and after, `check --bounds` on `buffers.nika`, the fails-before run on `$NIKAIA_OLD`, the cycle plus its fixpoint, the stream and channel tests, and pre-push. None was wasted. A first `check --bounds` would have shown the figure already held, but the sites still needed sorting.
4. **One change:** a `PROVED FELL` issue should say "first measure HEAD with `proved.nika`". The figure can recover through other commits before a builder starts.
5. **What the issue lacked:**
   - `wrong I7`: the issue points to `docs/briefs/bugs/proved.log`, but the file is `docs/briefs/solver/proved.log`.
   - `wrong I7`: by the time the run started, HEAD already met *Done when* (66.1 %).
   - `rules-gap`: the issue gave no site list. A `grep '^bounds in .*buffers'` of one report run is enough.
   - `knowledge: Prover | a count summed over recursive calls (n += f(...)) is #382; gathering into a mut Vec and reading .len() leaves no operation.`
6. Traps for the next builder:
   - `Fact: Prover | an integer addition the walk cannot prove may wrap silently in the lowered compiler (a channel::bounded(2^63-1) pool printed as -9223372036854775805 buffers), so an unproved operation can be a real defect: probe it with an extreme literal.`
   - `Fact: Core | nikaia check --bounds on a compiler/*.nika file checks the whole tools package and can pass the 120 s tool timeout: run it in the background.`
7. For the next builder in this area:
   - `Fact: Prover | measure the figure with target/fast/nikaia lower-std --bounds --asserts > R (3m36s warm, 2026-12-06), then copy R into the checkout and run nikaia run scripts/proved.nika -- R from the root.`
   - `Fact: Prover | 2026-12-06 HEAD 2773d0d66: 3740/4728 indexes, 1825/2761 operations (66.1 %); after c07b8fb0: 3741/4729, 1824/2748 (66.4 %).`
   - `Fact: Prover | 2026-12-06 c07b8fb0: buffers.nika has 27 operations, 26 proved; the one left (line 5675, index + 1) waits on #3284.`
