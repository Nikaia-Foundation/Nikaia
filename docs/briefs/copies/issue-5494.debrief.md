1. **Cost:** waiting, not building. `pre-push.nika` was cut off by my 540 s limit twice at machine load of about 20, and its one red (`walk-version`) came only in the third run and cost another `lower-std`/build cycle and a fourth run. My unfiltered sweep for false NK1135 ran over an hour and never finished.
2. **Looked up:** where a written type is checked (`widths_written`, `written_at`, `block_types` in `types.nika`) and read (`written_ty` in `declared.nika`); that ADR-286 and Part I refuse `i16` outside `extern`; the `WALK_VERSION` rule (ADR-prover-loops-v1 D19); which binary in `target/bins` was really unfixed, since `$NIKAIA_OLD` was identical to my own build after the resume.
3. **Checks:** `lower-std` fixpoint, clippy, fmt, `warnings.nika`, `--known`, filtered tests in both settings, new tests on the unfixed compiler, 4 `it` unit tests, pre-push, sweeps. Wasted: two cut-off pre-push runs, the unfiltered sweep, and the separate `warnings.nika` run (pre-push runs it too). The grep-narrowed sweep (547 + 40 programs) finished in minutes. Clippy was not rerun after the `WALK_VERSION` raise.
4. **One change:** in `builder.md`, "run `pre-push.nika` in the background with a long timeout, and first `-- --only lowered-digest,walk-version` on the staged files".
5. **Issue lacked:**
   - `knowledge: Core | A written type is checked in types.nika (widths_written, block_types) and read by written_ty in declared.nika, so a refusal in the first needs a sensible reading in the second, or follow-on messages come.`
   - `rules-gap`: the issue showed only the return position; `str` was also let through in other positions, and no rule I know of asks for the sibling positions of a missing check.
6. **Traps:**
   - `Fact: Core | Any edit to a walk file (bounds_*, prove*, prover_*), even one annotation, needs WALK_VERSION raised in bounds_proven.nika: y where kept walks still hold, x in doubt.`
   - `Fact: Core | After a local commit or a resumed run $NIKAIA_OLD may hold your own fix; cmp it with target/fast/nikaia before using it as the unfixed compiler.`
   - `Fact: Core | nikaia test --bless creates no missing .stderr; create it empty first.`
   - `Fact: Core | To look for false refusals, grep the programs for the affected form first; tests/compiler/tests has 3837 programs without .stderr (2026-12-27, cfb2d8d9).`
7. `Fact: none` (no topic section was named or worked in).
