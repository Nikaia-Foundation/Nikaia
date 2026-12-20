1. **Most time:** the one `lower-std`/build cycle, about 10 minutes of waiting. After that came deciding how to stage `lowered.rs`, which also held another agent's toml `include!`.
2. **Lookups:** the text of ADR-raw-sinks-1 D14, and whether a property fact should go through `.clone()` (neither ADR-381 nor D14 mentions `clone`). I also checked that `prove_terms.nika` can call package-wide helpers. The issue already named every function and file, so nothing else.
3. **Checks run:** the issue's probe and the new test on `$NIKAIA_OLD` (fails-before), the cycle, the probes on the new binary, `nikaia test --both-settings` with six filters (`a_path_`, `propert`, `plain`, `untrusted`, `guard`, `sink`), and pre-push. The `guard` and `sink` filters mostly re-ran tests the `a_path_` filter had already covered, so they were partly wasted. I skipped the fixpoint rebuild because the change does not touch the lowering.
4. **One change:** builder.md could give a ready-made way to stage only the digest hunk of `lowered.rs` (a `commit.nika --digest-only` option, say). I wrote a hunk filter by hand for it.
5. **What the issue lacked:** `complete`. The probe, the traced cause, the files and the ADR were all there and all correct.
   - `knowledge: Core | the probe in a Found line is written in one line; a real file needs `fn main() throws` and args built with `for a in cli::args()`, and `cli::args().nth(1) ?? "x"` makes a shorter test`.
6. Facts:
   - `Fact: Lowering and lower-std | When lowered.rs holds another agent's include!, stage only the LOWERED_DIGEST hunk (filter git diff -U0 to that hunk, then git apply --cached --unidiff-zero), list the file under Partial:, and commit.nika rewrites the digest for the set as committed.`
   - `Fact: Probes | A NK1308 probe needs a clean part before the guarded name (f"x/{d}") under fs::Root::Anywhere; a bare guarded name stays NK1308 by ADR-raw-sinks-1 D14.`
7. Work-area facts (raw sinks, a new topic section):
   - `Fact: Raw sinks and path guards | Named-property facts are keyed in prove_terms.nika property_name (path_through_clone for the first argument), guard recognition is prover_calls.nika guard_cond, and the sink check is prover_walk.nika raw_sink_guarded; tests are tests/compiler/tests/a_path_guard_*.nika (2026-11-21, 8292eaf5).`
   - No figures were measured.
