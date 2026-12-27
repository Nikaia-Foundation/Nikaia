1. **What cost the most:** finding where the lifetime is lost. I first followed the issue's suspected cause into `text_tiers.nika`, then checked the tiers. They turned out right: the target is correctly `Vec<&'static str>`. The real fault was the emitter's `AsRef::<str>::as_ref` at the two `text_slot_collects` sites in `emit_core_calls.nika`. I also spent turns ruling out a change to the View tier, which breaks a list handed back from a function.
2. **What I looked up:** ADR-text-representation-v2 D29 (Lasting lists are emitted as `Vec<&'static str>`); where `text_slot_collects` is set (`check_core_method.nika`, about line 1112) and where it is read (two places in `emit_core_calls.nika`); and the `__NikaiaKeep` precedent for a trait written inline into emitted Rust.
3. **Checks:**
   - Run: probes on the old and new binary, the new test on `$NIKAIA_OLD` (failed with NK1343), `nikaia test --both-settings` for 4 related tests, the `lower-std` fixpoint, clippy, fmt, pre-push.
   - Wasted: none really. The md5 fixpoint check repeated what `git status` of `lowered/` already shows.
4. **One change:** brief text-slot and lifetime issues with "emitted Rust first". Look at the emitted `.rs` of the probe (the `--emit` output) before suspecting a pass. That would have pointed straight at `as_ref`.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (text_tiers gives the target a lifetime the emitted code lacks) is false. The tiers rightly make the target `Vec<&'static str>`. The emitter's `AsRef::as_ref` push reborrows `&&'static str` for only as long as the list lives.
   - A slip of mine: the report's `Issue:` line says `complete` but should carry this `wrong I7`.
   - `rules-gap`: the issue did not include the emitted Rust line that rustc refuses, which would have located the fault at once.
6. **Traps the next builder will meet:**
   - Fact: Lowering | `AsRef::<str>::as_ref` on a `&&'static str` gives a `&str` that lives only as long as the reference. Code that must keep `'static` needs a deref (`*s`) or the inline `__NikaiaSlotText` trait in `emit_core_calls.nika`.
   - Fact: Lowering | A text-slot collect (`text_slot_collects`) is emitted in two places, the adapter `.map` and the loop's `__nikaia_out.push`. A fix to one must also be made to the other.
7. **Next builder in this work area:** Fact: none. My brief named no topic section, and I measured nothing.
