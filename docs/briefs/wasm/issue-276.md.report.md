Result: done
Files: crates/nikaia-std/src/hash.rs crates/nikaia-std/std.contracts crates/nikaia-std/Cargo.toml Cargo.lock docs/specification/30-nikaia-tooling.md tests/compiler/tests/wasm_library_keyed_map_is_seeded.nika tests/compiler/tests/wasm_library_keyed_map_is_seeded.stdout
Commit: On wasm32-unknown a keyed map hashes with keys drawn from the host once per instance
Fixes: #276
Body: Two commits from the wip/issue-276 draft (dc64da8d4), adapted to the decision of #4267: (1) host-random (new crates/unsafe crate, ADR-218) defines getrandom 0.3's __getrandom_v03_custom over the import env.nikaia_random, linked from nikaia-std on wasm32-unknown; the .js always supplies it ($random, crypto.getRandomValues, 65536 bytes a call); wasm_library_exports_its_entry_points now shows `imports: env.nikaia_random function` and the export __getrandom_v03_custom, and supplies the import; (2) hash::Keyed on wasm32-unknown is SipHash keyed once per instance from hash::random_keys (one getrandom::fill, std.contracts pub = false), native unchanged; Part III 15.3 names the import, the export, and what a host without the .js supplies. The draft's grammar test expected `ab 1` to fail, but `ident` takes alphanumerics (winnow-grammar frame.rs), natively too; the test uses `ab +`. Rust added for #557/#125: crates/unsafe/host-random/src/lib.rs (the platform call) and hash.rs's wasm32 Keyed/random_keys (ADR-platform-layer-v1).
Tests: nikaia test --both-settings --filter wasm_library_ 8/8 ok; wasm_library_keyed_map_is_seeded on $NIKAIA_OLD fails (load: the module imports env.nikaia_random, which this .js does not offer); it contracts:: 58 ok; check-unsafe-crates.sh host-random green, clippy --target wasm32 with the custom cfg clean; cargo clippy --all-targets clean; pre-push expectations red only on let_moved_read_again and a_moving_field_taken_out_of_a_parameter_still_keeps_it, red on $NIKAIA_OLD too
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: On `wasm32-unknown` a `HashMap`'s keyed hasher takes its keys from the host's `crypto.getRandomValues` once per instance instead of Rust's fixed `RandomState` keys (ADR-010 D5); every WebAssembly library imports `env.nikaia_random`, named in Part III 15.3.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (target/nikaia-project-tests 486M, / 38G free; new entry rlib/df8bcfe6 398 MB)
Reviewed: cdabb8cca473a68e47a62a441f79917bb8a53e15590f66a2e2ae630cd5bb2fbb
Pushed: local 24bc07d77a25ad1713873ce9a7100f6625956a58
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
