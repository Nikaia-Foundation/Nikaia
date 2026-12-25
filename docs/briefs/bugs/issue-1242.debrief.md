1. **What cost the most:** the NK1106 refusal of my own `scope.clone() with { caught_boxed: … }`. I had to trace two separate gaps in text_tiers, bootstrap a held-back line for one cycle, and lost one cycle when the old binary saw a half-made edit. The variant test that disagreed between settings (`error.full()` task lines) also cost turns.
2. **What I looked up:**
   - How a box handler is lowered: `caught_sum == ""` with `boxed`, and passing the error on as `return Err(e.into())` (ADR-280 D11).
   - That `emit_core_match_over_a_box` is where the catch-all arm is handled.
   - That `commit.nika` re-digests `lowered.rs` for each commit, so two commits can both list it.
3. **Checks:**
   - Useful: the probe, the four new tests with `--both-settings`, 65 related programs, the lower-std fixpoint, pre-push.
   - Wasted: the first related run, because my `tail` cut its summary and I had to run it again.
   - Not done: a run of the new tests on an unfixed build, because none was kept.
4. **One change:** builder.md should say to keep a copy of `target/fast/nikaia` before the first build (`cp … $S/unfixed`). Stash is barred, and without that copy the "fails on the unfixed compiler" rule cannot be met.
5. **What the issue lacked:**
   - `knowledge: Lowering | in a box handler `raise()` cannot take Box<dyn Error>; passing the error on is `return Err(e.into())`, decided per binding name.`
   - `rules-gap`: the issue did not say that a catch over a call of the program's own boxed channel never opened the box, which was a silent miscompile next to this defect.
6. Fact: Core | `scripts/commit.nika` prints about 15 of its own NK1308 warnings; run it with `2>/dev/null` to see the hunk list.
   Fact: Core | Two commits from one lower-std both list `lowered.rs`: the script stages the digest of each committed set itself.
   Fact: Lowering | A `with` over `x.clone()`, or over a struct declared in another file, was skipped by text_tiers (false NK1106), fixed in 8ff97e97 (2026-11-23).
   Fact: Core | A program test must end well, so a thrown-on-to-main variant reports through main's catch on stdout, and `error.full()` of a detached join differs between settings.
7. Fact: none
