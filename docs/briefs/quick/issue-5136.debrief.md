1. **Cost:** nothing large, about eight tool calls. The most avoidable part was one repeated round for the new test: `--bless` wrote nothing without a `.stderr` file, and my first fails-before run proved nothing.
2. **Looked up:** the commit that had already fixed it (cf95453af6, the fix for #5135), visible in `git log -3`. The issue named #5135 as possibly the same, but the brief did not say its fix was on HEAD. The suspected function was correct, so I needed no ADR search.
3. **Checks:**
   - Useful: the probe on HEAD and on two older binaries, the help's two ways out, two neighbouring shapes, the new test at both settings, `warnings.nika`, and pre-push.
   - Wasted: `probe.nika` with a `/tmp` path (refused), the first `--bless`, the old binary run through `nikaia test --project tests/compiler` (it stopped at NK1171 in the project, not in my program), and the first pre-push, run before the `.stderr` existed.
   - Not run: build, `lower-std` and clippy, since no compiler source changed.
4. **One change:** have the driver list, for each issue under *Possibly the same*, any `Fixes #N` commit already on HEAD. This run would then have started as "pin it with a test".
5. **Issue:** `complete`. The probe, the expected code and the suspected function were all right.
6. **Traps:**
   - Fact: Probes | `nikaia test --bless` on a new refusal test reports FAILED and writes nothing until an empty `NAME.stderr` exists beside it (2026-12-26, issue-5136).
   - Fact: Probes | Run fails-before with an older `target/bins/<sha>/nikaia` as `nikaia run` on a scratch copy of the test, because `nikaia test --project tests/compiler` can fail there on the project's newer code (NK1171) before it reaches your program.
   - Fact: Probes | `scripts/probe.nika -- --file` refuses an absolute path such as `/tmp/x.nika`; use `nikaia run /tmp/x.nika` or copy the file under `target/`.
7. **Next builder:** Fact: none (the brief named no topic section, and I measured no figures).
