1. **What cost the most turns.** The fix had to go into two places in `emit_function.nika`. After fixing the `source_at` path, `n.tag.trim()` still failed because it goes through the `inner_views` path, and I only found that by reading about 800 lines of the lifetime code. Next came the second cause in the keep plan, which my fix does not touch: I spent turns telling it apart from the first. Waiting for the overlapping background cycles also cost time.
2. **What I looked up that the brief could have given me.** Where the result's lifetime is chosen: `source_at`, `inner_views`, `lifted_whole` and the `'a`/`'r` declarations, around lines 650-1500. That `emit_lends_own_text` already exists. That `Keep::put` needs a `'static` value.
3. **Checks run.** The probe matrix on the old and new binary, one build cycle plus the fixpoint build, the new test, five related test filters, clippy, `cargo fmt` and pre-push. Wasted: the first cycle, built before I knew the trim shape takes a different path. The `lent_struct` and `text_of` filters overlapped the others.
4. **One change that would save the most.** builder.md should say: before the first build, print the lowered Rust signature for every probe shape, so a shape that takes a different emitter path shows up before a cycle is spent.
5. **What the issue lacked.**
   - `broke I7`: the cause was marked suspected on `source_nested` only. The `inner_views` path (ADR-text-representation-v2 D20) is a second place with the same defect.
   - `rules-gap`: the issue's probe passes a struct literal inside the call, which hits a separate keep-plan defect. No rule asks for the probe to be varied (local binding vs. call argument) so that each cause has its own shape.
   - `knowledge: Lowering | Keep::put needs 'static, so a struct of views built inside a call cannot be kept.`
6. **Traps for the next builder.**
   - `Fact: Lowering | A text result's lifetime is chosen in two places of emit_function.nika (source_at near line 821, inner_views near line 652); a fix to one misses shapes that go through the other.`
   - `Fact: Core | commit.nika drops a trailer written on the Attribution: line itself, so put Attribution: alone and the trailer lines under it.`
   - `Fact: Core | Waiting on a background job with pgrep -f on its own command text matches the waiting shell itself; wait with tail --pid on a known PID.`
7. **Work area.** `Fact: none`: the brief named no topic section and I measured nothing.
