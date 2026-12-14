Result: done
Files: crates/nikaia-std/src/compiler/views.nika crates/nikaia-std/src/compiler/ty.nika crates/nikaia-std/src/compiler/buffers.nika crates/nikaia-std/src/compiler/view_changes.nika crates/nikaia-std/src/compiler/lowered/views.rs crates/nikaia-std/src/compiler/lowered/buffers.rs crates/nikaia-std/src/compiler/lowered/view_changes.rs crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/nikaia.proofs tests/compiler/tests/mut_parameter_stores_its_own_view.nika tests/compiler/tests/mut_parameter_stores_its_own_view.stdout
Commit: views: a mut parameter whose own views go back into it stores itself, so its view fields share one lifetime
Body: `fn f(mut n: N) { n.b = n.a }` (or `n.value = Value::Int(n.raw)`) lowered to `n: &mut N<'_, '_>` and rustc refused it (NK1343, lifetime may not live long enough). `places_of` now records the self-store `n:n` in the ledger's `stores`, so the emitter writes `n: &mut N<'a, 'a>`; a one-argument call to a function of the unit now passes the callee's `stores` on (`both(mut p) { copied(p) }`); `buffers.nika` and `view_changes.nika` skip a self-store (it holds no other value's view). Found while building the fix for #3196 (the yaml walk that resolves plain scalars).
Part: #3196
Changelog: none
Reviewed: facb224486f1301e2f62744bc4fa44821f5716a3419871145b2d75881f671f71
Pushed: local ea323aa927ca7e0339b6bf91a369220178a3ae64
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwSpspVvrTQMgwWNUS
