1. **Most time:** working out what still links `pthread_create` in yaml `load` after the hooks. The calls go through the GOT in the dev profile, so the objdump caller search found nothing. Only grouping the symbol names showed it was rayon in `checked_text::chunks`. The build cycle and the test runs came next.
2. **Looked up that the brief could have handed me:** how a program test reads `nm` output (`list_push_keeps_its_growth_out_of_line`); where the generated `main` lands (`target/nikaia/gen/<name>/<name>.rs`); the std Nikaia API name `fs::read_to_string(p, fs::Root::Anywhere)`; and that a program build compiles against the working tree's std, so std Rust changes can be probed without a compiler rebuild.
3. **Checks:** one cycle; the new test plus its fails-before run against a HEAD copy; filters runtime, idle, worker, overlap, stdin, uring, fifo, drain; std `run_config`; std integration tests; clippy; pre-push. Wasted: the first un-blessed test run (it passed with no `.stdout`), `cargo test --lib rt::` (std has no unit tests there), and the yaml rebuild with checked-text's rayon feature off (another dependency turns it on again).
4. **One change:** builder.md should say a new program test without `.stdout` passes vacuously, so record it with `--bless` first and read the result.
5. **What the issue lacked:**
   - `rules-gap`: the decision listed pool, readiness and admission, but not std's own parallel work (rayon in `checked_text`). That part keeps `load.off` linking the thread start, so *Done when* could not hold.
   - `knowledge: Core | a new tests/compiler program with no .stdout passes; bless it with --bless and read the file.`
6. **Traps:**
   - `Fact: Probes | in a dev-profile binary, objdump shows calls between crates through the GOT, so trace who links a symbol by grouping symbol names (grep the rayon or spawn symbols), not by call addresses.`
   - `Fact: Core | checked-text's rayon feature is turned on through more than nikaia-std's own line in Cargo.toml, so removing it there changes nothing.`
7. **Runtime parts (new topic):**
   - `Fact: Runtime parts | the install hooks are rt::install_io / install_pool / install_admission (rt/mod.rs, worker.rs THREADS, task/gate.rs ADMISSION), and emit_entry.nika runtime_installs writes them from main's reaches.`
   - `Fact: Runtime parts | measure: nikaia build, then nm -D --undefined-only target/nikaia/bin/NAME; a file reader has 76 undefined symbols, without pthread_create (2026-12-13, 4ea7f0c1).`
   - `Fact: Runtime parts | yaml load has 85 undefined symbols and still imports pthread_create, dlsym and sched_getaffinity, only through checked_text::chunks' rayon check (2026-12-13, 4ea7f0c1).`
