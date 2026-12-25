Result: partial
Files: crates/nikaia-compiler/src/bounds_proven.nika crates/nikaia-compiler/src/keeps.nika crates/nikaia-compiler/src/prover_walk.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/bounds_proven.rs crates/nikaia-compiler/src/lowered/keeps.rs crates/nikaia-compiler/src/lowered/parse_numbers.rs crates/nikaia-compiler/src/lowered/project_settings.rs crates/nikaia-compiler/src/nikaia.proofs crates/nikaia/src/project.rs tests/compiler/tests/known/a_name_shadowing_a_parameter_keeps_nothing_of_it.nika tests/compiler/tests/known/a_name_shadowing_a_parameter_keeps_nothing_of_it.stdout tests/compiler/tests/a_name_shadowing_a_parameter_keeps_nothing_of_it.nika tests/compiler/tests/a_name_shadowing_a_parameter_keeps_nothing_of_it.stdout
Commit: A name that shadows a parameter hides it from the keep walk for its scope
Body: keeps.nika walked parameters by name per body, so a `let`, `for` binding, match arm or lambda parameter of a parameter's name counted what the local was handed to against the parameter (NK2105 at callers, #4394). The walk now narrows its KeepsBody for the scope (`keeps_without`); a local bound to the parameter still reaches it through the aliases, and a use the walk cannot follow keeps `every_parameter`. raw_sink_part and raw_sink_checked_part drop the `ref` NK1261 called redundant; project_settings_resolve now lends `target`, so its Rust caller passes the `&str`. WALK_VERSION 9.2 (y: prover_walk.nika changed only its signature).
Part: #4394
Changelog: A `let`, `for`, match arm or lambda parameter that shadows a parameter's name no longer makes the function keep that parameter (#4394).
Reviewed: cadd505cba42b3158ed44b1053b671e3e183b893f74e21f540f0c06ba874f5a7
Pushed: local 51d674b0a4af0b51160da0455f1809fcb7dd802f
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgjRw4muv7VDzhwED8
