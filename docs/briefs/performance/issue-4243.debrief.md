1. **Most time:** waiting. The lower-std, build and lower-std cycle took about 10 minutes, and the new test took about 1.5 minutes under `--both-settings`, because its release build compiles a new `std` for the codegen table. Reading the code took about 15 turns: the CLI, `run_fast`, `runs_without_cargo`, `Workspace::render` and the project variant.
2. **Looked up:**
   - The codegen table lives in two places: Nikaia `manifest.codegen` holds it as TOML text, and Rust `Manifest::codegen_for` returns it as values.
   - `runs_without_cargo` already sends any project with a non-empty table down the Cargo path.
   - How the guide's example check counts blocks: only ```nika blocks are lowered, against `tests/page-examples/EXPECTED.txt`.
   - The text of ADR-002 D5-D7.
   - That `nikaia bench` does not exist.
3. **Checks:**
   - Run: the cycle, the new test (on the new binary and on `$NIKAIA_OLD`), and the `test --std` filter.
   - Run: the specification drift example, the page-examples regeneration, clippy, the `manifest::` unit tests and pre-push.
   - Wasted: the first `--std --filter "release builds"`, which matched no test (the names are snake_case), and my check of whether `NIKAIA_CACHE_DIR` is set for test programs.
4. **One change:** builder.md should say that `nikaia test --std --filter` matches the snake_case name `module::test_name`, not the quoted title.
5. **Issue:**
   - `broke I4a`: item 1 gives `nikaia bench` a switch, but the CLI has no bench command.
   - `knowledge: Scripts | a `--release`-style build switch only has to make Manifest::codegen_for non-empty: runs_without_cargo then takes Cargo's path and the profile follows`.
6. Traps for the next builder:
   - Fact: Core | `nikaia test --std --filter` matches test names as `module::snake_case_title`, so a quoted title with spaces matches nothing and reports 0 passed.
   - Fact: Scripts | a new ```nika block in `guide/` changes `tests/page-examples/EXPECTED.txt`; regenerate it with `cd tests/page-examples && PATH=target/fast:$PATH nikaia run > EXPECTED.txt`.
7. For the next builder in the same work area (measuring):
   - Fact: Measuring | a single-file run keeps its binaries under `~/.cache/nikaia/run/<stem>-<hash>/target/nikaia/`: the plain one in `fast/slots/*/`, a Cargo or `--release` build in `bin/`. Both run under callgrind directly.
   - Fact: Measuring | `benches/map/linear.nika lin 413` counts 953,462,990 Ir plain and 101,914,462 Ir with `--release` (2026-12-20, 0f9e45e8f plus f3351c5f).
