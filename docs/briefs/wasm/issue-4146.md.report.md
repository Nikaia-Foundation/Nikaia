Result: done
Files: .github/workflows/nikaia.yml
Commit: ci: check that std builds for wasm32-unknown-unknown
Body: nikaia.yml's lint job (every code push, beside clippy) gets a step that adds the wasm32-unknown-unknown target and runs cargo check -p nikaia-std --no-default-features --features reentrancy-check --target wasm32-unknown-unknown, with --cfg getrandom_backend="custom" given through CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS so the host build's cache is untouched. Earlier commits of this issue: "byte-window and task-block build on a 32-bit target" (CLOSED is 2^62 on x86-64, the top bit elsewhere with limit's sum checked per addition; the three == 24 claims are 3 * size_of::<usize>()) and "std: standard output's descriptor is a Unix call, Unsupported elsewhere" (Fd::file through a cfg(unix) stdout_file). The wasm check also prints two warnings outside the issue's files (checked-text lib.rs:331 unused c_char, child-usage cap.rs:68 unused command), left as is.
Fixes: #4146
Part: #111
Pushed: local bbcad31a5ca1daef1ce19189de7ebe8c6aacc522
Tests: wasm cargo check passes with the three commits and fails on HEAD's tree (git archive copy: byte-window E0080 shift by 62); sh scripts/check-unsafe-crates.sh byte-window task-block green (fmt, tests with and without features, clippy, Miri both models); cargo clippy -p nikaia-std --all-targets -D warnings green; cargo build --profile fast -p nikaia green; print probe (println, print) prints as before; pre-push green, expectations 964 tests
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: std compiles for wasm32-unknown-unknown without async-io — byte-window's closed word and task-block's size claims hold on 32-bit targets, standard output's descriptor answers Unsupported off Unix, and CI's lint job checks the wasm build (#4146).
Issue: complete
Comment: #4146 Built: byte-window CLOSED (2^62 on x86-64, top bit elsewhere with limit checked per addition), task-block three words, Fd::file cfg(unix) else Unsupported, and a step in nikaia.yml's lint job running the wasm cargo check; the step runs rustup target add itself, so the runner needs nothing more.
Friction: check-unsafe-crates.sh stopped on 'cargo-miri is not installed' for nightly; rustup toolchain install nightly --component miri --profile minimal and cargo +nightly miri setup fixed it (about 1 minute)
Disk freed: scratch HEAD copy and its target removed; target/nikaia-project-tests absent, / 52G free of 252G; no new cache entry over 100 MB
Reviewed: b8bc7cd3fcbd71151f75410c6e0c3ef95e03794ec06782bca7ec77d5d9981de1
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuaBq79iLDvmojLDGR
