Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none run (nothing built); survey of packages/logic/nikaia.proofs at bccc04a3b: 72,536 lines, `proved R(` 50,151, `proved S` 7,562, `proved st:` 51; step kinds in the 51 step logs: c 136, l 116, r 94, f 51, no i, no d; entries whose steps are Input/Learn/Delete only: 0
Gate: green
Deviation: none
Found: the proof book carries no question, so no checker outside the prover can replay a clausal step: an entry is `<SHA-256 of the question in Base85N> proved <certificate>` (packages/logic/nikaia.proofs head, e.g. `(T]vzFu2r15SK!33O]j(^Y{eQtt0*-dY@8.1OXnP proved st:cl28.l15/1.1,cl31.l56/1.1,r41/2,r42/2,f14.29.30.57/e43.e44/1.1/1,l/7.14.15.36.45`), and the `st:` log is the trimmed form whose first entries are the query's clauses, implied and not written (sv_check_trimmed, packages/logic/src/sv_check.nika:81-117 adds `query.clauses[c]` from the SvQuery the prover rebuilds); Lean's `verifyCert cnf cert` needs `cnf`, which only a re-run of the prover over the source can give; an export of each question's clauses next to the book (a new `.nika` writer, which this issue forbids) or a decision that the book stores them is needed; no decision yet (traced: sv_check_from takes `query: ref SvQuery`, the book key is a hash only)
Found: no entry of packages/logic/nikaia.proofs has a clausal-only certificate, so the issue's Done-when set ("per book entry whose certificate uses clausal steps only") is empty and item 3's test ("an entry whose certificate is clausal only, accepted") has no entry to take: of 72,536 lines, 57,713 proved entries are the `R(h..,c..)`/`S0[..|..]` certificate of logic_normal.nika (lg_certificate_from), not step logs at all, and each of the 51 `st:` logs mixes `c`/`r`/`f` steps with its `l` steps (count: `grep ' proved st:' packages/logic/nikaia.proofs | sed 's/.* proved st://' | tr , '\n' | cut -c1 | sort | uniq -c` gives c 136, f 51, l 116, r 94); the scope needs a decision (replay the `l` steps of mixed logs with the c/r/f results as unchecked inputs, or another corpus); no decision yet
Needs: supervisor decision: where the Lean checker gets each question's clauses (the book holds only the question's hash), and which entries it replays given no clausal-only entry exists in packages/logic/nikaia.proofs
Changelog: none
Issue: broke I3: it cites ADR-prover-foreign-checker-v1 D1-D5 and its §6, but no such ADR exists in docs/specification/adr/ on develop (grep `foreign-checker` in docs finds nothing); broke I2: "Where it stands" says a book entry carries `proved` with the certificate and implies the step list of Input/Learn/Delete is in it, but the book holds no question clauses and no Input or Delete step, and no clausal-only entry, so items 2-4 cannot be built as written; rules-gap: an issue that builds an outside checker of a file format should show one real entry and the data the check needs from it
Owner: none
Comment: #4289 The Lean checker (#4294) is blocked: nikaia.proofs keys each entry on the question's hash and the `st:` logs imply the query's clauses, so a checker outside the prover has no CNF to hand `verifyCert`; and none of the 51 step logs in packages/logic/nikaia.proofs is clausal-only (c 136, f 51, l 116, r 94 steps; no i/d). The 57,713 other proved entries use the R/S certificate format, not step logs.
Friction: the ADR the issue builds on (ADR-prover-foreign-checker-v1) is not in the repository, so its D1-D5 could not be read; elan was installed in ~/.elan (no toolchain fetched) before the format survey showed the block
Disk freed: none; target/nikaia-project-tests 1.6G, / 30G free of 252G, no cache entry created
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Needs: #4318, #4319
