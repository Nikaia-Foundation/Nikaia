1. **What cost the most:** formatting the file. Running `nikaia fmt` on `check_core_call_on.nika` rewrote about 519 lines of HEAD's own code, because that file was never in fmt style. I had to restore HEAD's copy and lay out my hunks by hand from a scratch fmt copy. Second was tracing past the issue's suspected site, `check_arguments.nika`, to the real cause in `check_core_call_on_a_view_given`.
2. **What I had to look up:** the issue cites ADR-views-v4, which no longer exists, so I had to find v5 D5/D32 and tether D27 myself. I also had to find #2990's existing text-only check `check_core_call_on_own_kept_as_a_view` and the `CheckLocal` fields (`id`, `lent`, `view_of`, `changing`, `without_mut.kind`).
3. **Checks run and wasted:**
   - Ran: 10 shape probes on the old binary, one lower/build/lower cycle plus a fixpoint build, the 2 new tests with `--both-settings` (and once on the old binary, where the refusal test failed), clippy, and `pre-push` including expectations (890 tests).
   - Wasted: the extra fixpoint build and `lower-std` (lowered output had not changed), and the first full-file fmt attempt.
   - The disk command printed no cache size: `target/nikaia-project-tests` did not exist afterwards.
4. **One change that would save the most:** a builder.md line saying that some HEAD `.nika` files are not in fmt style, so fmt a scratch copy and take its layout for your own hunks only.
5. **What the issue lacked:**
   - `wrong I7`: the suspected store-escape path in `check_arguments.nika` is not the site; the cause is `check_core_call_on_a_view_given` taking every field or index read as a view, whatever its root.
   - `wrong I5`: the issue cites ADR-views-v4, which no longer exists (v5 is current).
   - `broke I7`: the issue does not name the other shapes (the whole-struct local, the lent-parameter field), so I had to probe them; both are now `Found:` lines.
   - `knowledge: Lowering | nikaia_std::block::names::Vec has no may_dangle, so a later-bound local whose part is pushed into an earlier list fails rustc even inside main`.
6. **Traps for the next builder:**
   - `Fact: Core | nikaia fmt on a whole compiler .nika can reformat hundreds of lines of HEAD's own code; fmt a scratch copy and apply only your hunks' layout.`
   - `Fact: Core | scripts/probe.nika --file refuses paths outside the working directory; run target/fast/nikaia run X.nika from the scratch dir instead.`
7. **Work area:** `Fact: none` (the brief named no topic section, and I measured no figures).
