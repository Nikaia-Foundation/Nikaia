1. **Cost:** compile cycles. Each cycle with `lower-std` took 4 to 12 minutes: one missed calls of code locals, one failed on a rustc error, one was for the shorthand-handle fix. `scripts/warnings.nika` at about 3 minutes per file and a full-corpus check I aborted after about 20 minutes also cost time.
2. **Looked up:** how a read is recorded (`reads_on_paths`, `read_index`, `seq`), that a call `f(1)` of a local is no recorded read, where `Shared` handles are decided (`handles_read_again`), and what `nikaia test --known` moves.
3. **Checks:** `lower-std` fixpoint, fmt, clippy, unproved, touched tests at both settings, `it` specification/sharing, a 518-program corpus check, pre-push. Wasted: the full corpus run, `warnings.nika` per file (pre-push counts it), and clippy plus the first touched-test round, repeated after the late fix. `cargo test --lib check_` matched 0 tests.
4. **One change:** builder.md should say to run the touched-test filters right after the first green build, before clippy and the other checks. I found the red handle test last, which cost another two cycles.
5. **Issue lacked:**
   - `broke I7`: the cause's other forms, a lambda bound by `let` and called (`f(1)`), and a `Shared` handle, which must be duplicated, not refused.
   - `knowledge: Core | A test in the touched area can already be red on the lane's HEAD, so run it on the old binary before searching your own change.`
6. **Traps:**
   - `Fact: Lowering | A number from Map.get narrowed by != null and used as an index lowers to &i64 and fails in rustc (seen 2026-12-27); a ?? default avoids the narrowed form.`
   - `Fact: Core | scripts/warnings.nika on one compiler .nika takes about 3 minutes; pre-push already checks the census of the staged files.`
7. **Same work area (moves and hand-overs):**
   - `Fact: Moves and hand-overs | Key files: check_takes.nika (first_read_after, kept_use_after, handles_read_again), check_walked.nika (NK2305 against NK2105), check_core_places.nika (literal fields).`
   - `Fact: Moves and hand-overs | A later use is asked with read_again_after, which counts kept lambdas too; first_read_after alone misses them (87e54aad, 2026-12-27).`
   - `Fact: Moves and hand-overs | False-refusal check: nikaia check over the 518 of 5183 test programs that bind lambdas, plus packages, examples, tools and scripts, took 2m56s with 3 jobs (2026-12-27, the working tree before 87e54aad).`
