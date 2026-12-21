1. **What cost the most:** getting past the bootstrap. Under the strict std check the new binary refused about 45 of the toolchain's own NK1308 sites. lower-std writes nothing if any file is refused, so it could not lower its own fix. I had to lower with the old binary, build, then run the fixpoint, which cost about two full cycles. Second came the ICE where NK1308 dropped an NK1245 (check_walked), found only by a test.
2. **What I looked up that the brief could have handed me:**
   - the std file check (check_against in sysroot.rs) reads no manifest;
   - `cli::args()[i]` does not compile, `nth(1) ?? "x"` is the idiom;
   - `nikaia check` needs a FILE argument;
   - where the allow filter lives (`project_check_let_raw_sinks_through`).
3. **Checks run:** fails-before runs on old/nikaia and on mid-nikaia, the touched `.stderr` tests, the project:: unit tests, clippy, pre-push, and the cold lower-std measure. Clippy caught two Rust it tests calling check() with the old arity; `cargo check` had not built the tests. **Wasted:** the first cycle with the new binary, which was bound to refuse the toolchain.
4. **One change that would save the most:** builder.md should say "a change that makes a check stricter: lower with the old binary first, then build, then the fixpoint", and "`cargo check --all-targets` catches a changed signature in the it tests".
5. **What the issue lacked:**
   - `broke I4`: it did not say that a warn default must also reach std's own check, which reads no manifest. Without that, about 45 toolchain sites stop lower-std.
   - `wrong I4`: the note that ties this issue to #2332 is reversed; #2332 depends on this issue.
   - `rules-gap`: D14's wording ("passes under a clean root") does not fit, since a name under a clean Dir was never a sink.
   - `knowledge: Lowering | lower-std is atomic, so a compiler that refuses std cannot lower its own fix; lower with the before binary.`
6. **Traps the next builder will meet:**
   - `Fact: Core | lower-std writes no file when any file is refused, so a new refusal in std is lowered first by the old binary, then built, then the fixpoint run.`
   - `Fact: Core | a changed project::check() signature also breaks crates/nikaia/tests/it (send.rs, errors_lowering.rs); run clippy --all-targets before the cycle.`
   - `Fact: Slices | cli::args()[i] gives NK1245; write cli::args().nth(i) ?? "default".`
   - `Fact: Lowering | check_walked drops NK1245 when another error exists, so a finding demoted to a warning later must be excluded there, or the build ICEs with NK1343.`
