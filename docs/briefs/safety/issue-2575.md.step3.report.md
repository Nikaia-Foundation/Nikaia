Result: partial
Files: scripts/miri-pointers.nika .github/workflows/stage.yml crates/unsafe/privileged-start/src/lib.rs
Commit: The test programs with a pointer operation run under Miri, Stacked and Tree Borrows, in Stage (ADR-pointers-v1 D11)
Body: scripts/miri-pointers.nika picks each tests/compiler program that says `use std::raw`, runs (a .stdout, no .stops/.stdin, an empty or no .stderr) and stands alone (no compiler_tests::, no std::process or std::net), lowers it with target/fast/nikaia into a binary of a crate under target/miri/crate beside nikaia-std (without its default features: the io_uring ring and TLS), and runs it with `cargo +nightly miri run` twice, Stacked Borrows and Tree Borrows, isolation off; each output must be the test's .stdout. A run Miri stops at an operation it does not model (a C function without a shim, fdopen) is listed and fails nothing. stage.yml: job pointer_programs_miri (where arm64 or unsafe is needed, i.e. the compiler, runtime, unsafe crates or dependencies changed), which promote waits for. privileged-start answers false under cfg(miri) (Miri has no getauxval; every program asks at start). Today 34 programs, 68 runs, 0 failed, 1 program (a_c_function_keeps_a_buffer_from_raw_alloc) stopped at fdopen in both models.
Part: #2575
Changelog: CI: the test programs with a pointer operation run as lowered Rust under Miri, with Stacked Borrows and Tree Borrows, before `main` moves (`nikaia run scripts/miri-pointers.nika`, ADR-pointers-v1 D11)
Reviewed: 0d1a13b807636c81387017c5b2d2afd0eb45d17c35daaa03b73e9182d36bf48f
Pushed: local 70694ccaf1b304c66c644b133cc466d995aa60d3
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
