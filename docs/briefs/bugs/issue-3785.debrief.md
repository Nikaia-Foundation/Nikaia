1. Nothing stood out: about 7 tool calls. The largest cost was reading some 900 lines of `text_tiers.nika` in the same step as the first probe, before I knew that the probe passes.
2. I looked up the commit that fixed it. The `#4412` in the code comment misled, since `git log --grep='#4412'` lists benches and grammar commits. `git log -S"<comment text>"` on the file found 3c587122b6 (the fix for #4525).
3. Checks run:
   - The Found's probe, a variant with a second field, the positional twin, and an owned/lent mix in both forms, all on `$NIKAIA_OLD`.
   - The new test with `--both-settings`, `pre-push`, and the `commit.nika` dry run.
   - None were wasted, though most `pre-push` steps skipped, as expected for a test-only commit. I did not run fails-before, so 3c587122b6 as the fix rests on its diff.
4. The driver could run a `Found:` issue's probe on HEAD's binary before starting a builder, and put the output in the brief. This run would then have been "pin a test" from the first turn.
5. `complete`: the probe, the traced cause and the ADR were there, and the first *To build* item foresaw a fix landing under another issue's number.
   - `knowledge: Probes | A probe that already passes is traced to its fix with git log -S on the code at the cause the Found names, since the fix's message may name neither the issue nor its topic.`
6. Traps:
   - `Fact: Probes | Run the issue's probe alone in the first call and read the compiler source only if it still fails; #3785's passed, and the source reading served only to name the fix.`
   - `Fact: Lowering and lower-std | The doc comment on TextDeclared.variant_fields in text_tiers.nika still says "not a position", but since 3c587122b6 (2026-12-21) a named variant's field is also in declared.fields, keyed (E::V, field), and is a tier position.`
7. My brief named no topic section, and I measured no figures.
   - `Fact: Text tiers | A positional variant part is TextOwner::Variant and flows through flow_payload; a named one is TextOwner::Field("E::V", field) and flows through tier_struct_field; both ask part_read_in_place (text_tiers.nika, read at 9779afaa0e, 2026-12-23).`
