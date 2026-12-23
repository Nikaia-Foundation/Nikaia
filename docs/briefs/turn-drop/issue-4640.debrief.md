1. **Cost:** the one build cycle (`lower-std`, build, `lower-std`), then the 69 touched tests with clippy. Finding the cause took few turns, since the issue's comment had traced it.
2. **Looked up:** the attribute condition and the `here_twin` branch in `emit_function.nika`, and which suffixes the emitter gives functions (`__atomic`, per type, per field, per comptime value). The brief could have given their line numbers.
3. **Checks:**
   - Run: the new test on the old and new compiler, the probe as a project (depth 3, not 18), 69 filtered tests, `cargo fmt`, `lower-std` fixpoint, clippy, pre-push.
   - Wasted: clippy ran twice, because my first `grep ... | head` filled up with manifest warnings and hid the result.
4. **One change:** `builder.md` could give the clippy call as `cargo clippy ... >LOG 2>&1; echo $?`, since the exit code settles it and the warning lines do not.
5. **Issue:** `complete`. The body still said "suspected", but the comment corrected it.
6. **Traps:**
   - Fact: Tests and the gate | `cargo clippy --all-targets -- -D warnings` prints manifest warnings (`unused workspace dependency`) and still exits 0, so judge it by its exit code, not by a grep for `warning:`.
   - Fact: Core | `nikaia lower F.nika` followed by a grep for the function in `F.rs` shows which `#[allow(...)]` attributes an emitted copy carries, without a build.
7. **Same area:**
   - Fact: Emitted function copies | `emit_function.nika` writes `NAME__here` in its `here_twin` branch as a second signature, so an attribute pushed before the first signature does not reach the twin (1aa40f80, 2026-12-23).
   - Fact: Emitted function copies | `emit_local_name` in `emit_misc.nika` still gives a binding that shadows a lowercase `comptime` the name `NAME__nikaia_local`, which draws the same lint (seen at 1aa40f80, 2026-12-23; reported as a `Found:`).
