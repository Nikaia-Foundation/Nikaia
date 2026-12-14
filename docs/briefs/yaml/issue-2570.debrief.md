1. **Most time:** build cycles of 7–10 minutes each, seven in total. Two were wasted: a temporary `eprintln` trace that `lower-std` refused (NK2105, a name moved earlier in the function), and an NK1125 on `fns[key]?.fed.clone()`. Tracing why `Event.value` stayed owned in a trait impl took about 20 turns across `text_tiers.nika`: `lendable_parameter` and `walk_function` both skip a trait's methods.
2. **Looked up:** D32's text now lives in ADR-views-v5 (views-v4 is archived and keeps its D numbers). `FnArg.from_param` already existed for text positions. Result-`from` plumbing is spread over about ten files (`hb_trait_from`, `emit_trait_method`, `rsrc_trait_result`, `declared.nika` borrows). The keep-frame for D32 arguments is `contract.stores`, read in `buffers.nika` and `view_changes.nika`.
3. **Checks:**
   - Worth it: probes on the old binary (inherent vs trait vs free function, text vs struct), the trace run that found the `lendable_parameter` gate, pre-push expectations (861 green), the `trait_from` and `keep_mark` filters.
   - Wasted: one cycle lost to the refused trace, a standalone `nikaia check` of one compiler file (killed after 10 minutes), and two sleep or poll waits.
4. **Change that saves the most:** builder.md should say that a temporary trace in compiler `.nika` must not name a moved local, and that one cycle should carry the trace and the candidate fix together.
5. **What the issue lacked:**
   - `broke I5`: Done-when names no refusal code or message for the trait without `from`, and D32 does not say which refusal it is.
   - `broke I7`: no probe; the issue's example (`n: Node`) never says the trait-impl path fails today for both the struct and the text shape.
   - `knowledge: Lowering | text_tiers skips trait methods (of_a_trait) in walk_function lent_fields and in lendable_parameter, so any trait-signature view rule has to open those two gates`.
6. Traps:
   - `Fact: Core | A temporary eprintln trace in compiler .nika is refused by lower-std (NK2105) if its f-string names a local already moved into a variant; print via the AST (ask.names.resolve(field.name)).`
   - `Fact: Lowering | A method call never consults the callee's contract.stores (buffers.nika stored_arguments is reached only from call_origins), so a D32 argument made after the mut list fails rustc for methods but not for free functions.`
   - `Fact: Probes | A trait-impl probe of views must also run the free-function and inherent-impl twins: text_tiers treats each of the three differently.`
7. Views lane:
   - `Fact: Views | A trait method's mut-from sources are FnDecl.fed (text_tiers.nika hb_traits_fed); emit_trait_method shares 'r with them; check_keep_marks keep_marks_fed_without_from refuses the case without from (commit 24fe0fee, 2026-12-14).`
   - `Fact: Views | A full cycle (lower-std, fast build, lower-std) after a text_tiers.nika change took about 9 minutes on 2026-12-14 (24fe0fee).`
