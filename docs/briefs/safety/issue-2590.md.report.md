Result: done
Files: crates/nikaia-std/src/compiler/prove_terms.nika crates/nikaia-std/src/compiler/prover_walk.nika crates/nikaia-std/src/compiler/lowered/prove_terms.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs tests/compiler/tests/a_path_guard_on_a_clone_proves_the_name.nika tests/compiler/tests/a_path_guard_on_a_clone_proves_the_name.stdout
Partial: crates/nikaia-std/src/compiler/lowered.rs
Commit: A path guard written on a .clone() proves the name (ADR-raw-sinks-1 D14)
Body: Probe `let d = args[1].clone(); if !path::is_below(d.clone()) { return }; println(fs::read_to_string(f"x/{d}", fs::Root::Anywhere))` gave NK1308 on HEAD ef5e2851e; now none, as for `is_below(d)` (D14: a guarded name is proved). Cause traced as the issue said: prove_terms.nika property_name keyed the fact by path_of(args[0]), null for `d.clone()`. New path_through_clone (prove_terms.nika) reads the first argument through a `.clone()`; property_name, prover_properties_in and raw_sink_name use it, so every named property call `p(x.clone())` is keyed under `x` (a clone holds the same value; the callee changes nothing, ADR-381 D1).
Fixes: #2590
Tests: new a_path_guard_on_a_clone_proves_the_name gave two NK1308 warnings on $NIKAIA_OLD (ef5e2851e), green on the new binary both settings; nikaia test --both-settings --filter a_path_ / propert / plain / untrusted / guard / sink all green (19+11+15+8+52+10); lower-std of the new binary moves only my two lowered files; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A path guard on a clone proves the name: `path::is_below(d.clone())` and `path::is_component(d.clone())` now prove `d` for a later sink, as the guard on `d` does (ADR-raw-sinks-1 D14).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 1.3G, / 14G free)
Reviewed: 9db0f7982e8b0a1d7ad70a12d8baf1f41996e9224796bd7dc05640bef9bdb548
Pushed: local 8292eaf56f29692b07f353a5cbfe43df5ed07093
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
