Result: done
Files: scripts/unproved.nika crates/nikaia-std/src/nikaia.unproved crates/nikaia-std/src/runtime/nikaia.unproved crates/nikaia-compiler/src/nikaia.unproved tests/compiler/tests/unproved_ratchet_fails_when_a_count_grows.nika tests/compiler/tests/unproved_ratchet_fails_when_a_count_grows.stdout .github/workflows/suite.yml docs/specification/adr/adr-prover-refusals-v1.md .gitignore
Commit: A ratchet of std's and the toolchain's unproved checks apart from lower-std
Body: scripts/unproved.nika runs `nikaia check FILE --unproved-checks=error` per package (std modules, runtime, compiler), counts the refusals by kind (index, overflow, division, pub-field NK1316) and compares them with DIR/nikaia.unproved; --check fails when a count grows, --refresh writes a count that fell, never one that grew. CI's ledgers shard runs it after the ledgers step; lower-std and pre-push do not. ADR-prover-refusals-v1 D5 names it. .gitignore drops the target/ that `nikaia check` of a std or compiler file leaves in its src/. New compiler or std code with an unproved check now fails the suite until guarded.
Fixes: #4102
Tests: new unproved_ratchet_fails_when_a_count_grows (both settings) passes, FAILED with scripts/unproved.nika absent; a copy of std with one added `xs[i]` gives `std: grew: index 11 (ledger 10)`; lower-std 0.13 s, lowered/ unchanged; pre-push green
Gate: green
Deviation: the check runs at `--unproved-checks=error`, not `warn`: at warn only NK1316 is reported (ADR-prover-refusals-v1 D5), so it could not count indexes, overflows and divisions
Found:
Needs:
Changelog: Unproved checks of std and the toolchain are counted: `nikaia run scripts/unproved.nika -- --check` fails when std's or the compiler's unproved indexes, overflows or divisions grow (ledgers nikaia.unproved, 2026-12-19: std 10/52/6, runtime 9/64/1, compiler 1017/1012/5, no NK1316 site)
Issue: meets I1-I13; the check of the compiler package takes about 1.5-2.5 min wall (6 min CPU), so it fits the CI suite, not pre-push
Owner:
Comment: #4043 once std is lowered at `warn` (item 4), scripts/unproved.nika could read NK1316 from the lowering; the index/overflow/division counts still need a check at `error`
Friction:
Disk freed: target/nikaia-project-tests 560M, / 43G free of 252G; no new cache entry over 100 MB
Reviewed: 9b445b02ba403f77ab509d0d81c1f10fa8ab9339a7202bf2301629ce4834a6a9
Pushed: local 8457219e7a2cb6f49d3b9c672b6b07255fe7e952
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhfkyvaANYaLDjyWFkZ
Supervisor: 2026-12-19: accepted: counting at `error` sees every unproved index, overflow and division as well as NK1316; that is what #4102 means by gaps, `warn` would only show NK1316
