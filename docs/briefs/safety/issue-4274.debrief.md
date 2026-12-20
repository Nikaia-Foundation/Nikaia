1. **What cost the most.** First, the bootstrap of a runtime struct crossing into a new Rust platform call: the runtime's own `Command` and the contract's `process::Command` are different types to the checker, which took three `lower-std` tries plus a rebuild. Second, 42 `drive_*` tests failed because of the E0382 view-list drop after a move into a receiver; tracing and fixing it took a run of the 107 script tests, a cycle and a rerun. Third, the WALK_VERSION raise re-proved std, about 15 minutes.
2. **What I looked up that the brief could have handed me.**
   - The raw-sink dispatch is `prover_raw_sink` in `prover_walk.nika`, keyed on callee strings.
   - D19 is not in the compiler yet.
   - Text can't be cut at computed positions, so scanning goes through `s.bytes[i]` and `b[a..<c].text()`.
   - `cli::args()` holds the program name first.
   - A change to `prover_*` needs WALK_VERSION raised.
3. **Checks.** Useful: probes on the old binary, `nikaia check` of each migrated script compared with HEAD's findings, the fails-before runs, pre-push. Wasted: the first fails-before run of a std-only test without `NIKAIA_SYSROOT`, which passed for nothing. Also the item-3 test with a named literal list, which hit my own wrong contract signature.
4. **One change that would save the most.** builder.md could say: "a new `std.contracts` entry for a runtime struct passed to a Rust primitive is written with the runtime's unqualified type name (`ref Command`), not `process::X`".
5. **What the issue lacked.**
   - `rules-gap`: step 6 says "every expected output byte for byte", which cannot hold for a `.stderr` test.
   - `broke I8`: the issue doesn't say that tests hold `process::run` inside child-program strings, or that `scripts/scratch-root.nika` matches its text.
   - `knowledge: Self-hosting, std and contracts | inside std's runtime, a contract signature names a runtime-defined struct by its bare name (ref Command); process::Command there draws NK1102/NK1103`.
6. Traps for the next builder:
   - `Fact: Core | A change to crates/nikaia-compiler/src/prover_*.nika or bounds_*.nika must raise WALK_VERSION in bounds_proven.nika (pre-push walk-version), and the next lower-std re-proves std for 10+ minutes.`
   - `Fact: Self-hosting, std and contracts | A std method that only loops over a Vec parameter lowers it to &[T], so its contract must say ref Vec; to keep the list (as process::run's env did) hand it whole to a keeper (next.env.extend(pairs)) and write keeps = [..].`
   - `Fact: Self-hosting, std and contracts | Private helpers in a runtime .nika share one namespace with every other runtime file (NK1148 on joined vs text_lines.nika); prefix them.`
   - `Fact: Scripts | cli::args() yields the program name first; collect into a Vec, guard len() >= 2 (else NK1302 on args[1..]), and open paths under fs::Root::Dir(".") after path::is_below.`
7. For the next builder in this area:
   - `Fact: process::command move (#4274) | Tool: nikaia run tools/process-command.nika -- FILES; read its "N moved, M left" lines whole, and verify each file with nikaia check against HEAD's findings.`
   - `Fact: process::command move (#4274) | As of c975446f (2026-12-20), 1887 sites in 707 .nika files are left, almost all tests/compiler/tests (calls inside child-program strings the tool leaves), plus 8 crates/nikaia-compiler/src files that need a lower-std cycle after the tool.`
