Result: partial
Pushed: local e7694d0ec5
Tests: 9 new tests/compiler/tests/a_raw_pointer_*: 8 NK2307 .stderr (returned, handed back, to_address, C function, param field, push into param, returned struct, keeping callee) and a_raw_pointer_that_stays_in_its_scope_builds (.stdout); the 8 refusals all build unrefused on $NIKAIA_OLD (ee2796813fc3), so each fails there; --filter pointer 23, raw_ 58, extern 1, c_function 13, unsafe 19, address 8, all green; lower-std fixpoint clean, clippy clean, pre-push green
Gate: green
Deviation: The "given to a task" case of D6 is left to the existing NK2501 (D9, test a_task_that_uses_a_raw_pointer_is_refused), not given an NK2307 of its own. The C-function case is recognised by the name of an extern declared in the same unit.
Found: none
Needs: supervisor decision: D10 (item 10) needs a channel for the checker's pointer operations to reach project_check_check, which knows the package. ProjectCheckHost::check_against hands back findings only, the CheckFacts stay in project.rs's CheckHost, and foreign::check is Rust. Without new Rust in project.rs, the only way is a carrier finding (an NK1309 for every pointer operation, removed again by each check_against caller), which is a workaround. Decide: either a Nikaia-side host method for pointer_operations, or move CheckHost.
Changelog: A raw pointer into a place does not leave the place's scope: returning it, keeping it in a parameter, handing it to C or turning it into an integer is refused with NK2307 (ADR-pointers-v1 D6).
Issue: meets docs/issues.md; items left: 4 (the "place ended" and "inserted anchor move" sub-cases), 8 (D8 ledger), 10 (D10, waits on the decision above), 11 (D11 Miri in CI, I9: a CI workflow change the supervisor runs)
Comment: #2575 Item 6 (NK2307) built in e7694d0ec5. D8 probe: a program-level `extern { fn puts(p: raw::Pointer[u8]) -> i32 }` is written to nikaia.contracts with no `locks` line, which reads back as Lock::No (ledger.nika `locks` key), against ADR-c-boundary-v1 D4 (`locks` may), so D8's "as an extern" has no fail-closed entry to copy yet. A fn filling raw::alloc memory (`fill`) and its caller get no `locks = "?"` either. ledger_items.nika declared_extern and locks.nika are the places for item 8.
Friction: none
Disk freed: target/nikaia-project-tests 1.1G, / 9.4G free; new cache entry over 100 MB: rlib/df8bcfe6… 1017 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDvbkNUUMs8HdjJ8ixV
