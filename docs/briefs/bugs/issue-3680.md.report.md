Result: done
Files: none
Commit: none
Body: By design, nothing committed. Probe (test with `async(detached)` -> `async(handle)`, `nikaia run` on 53e22a571) draws NK2104 "Both touch socket, and one writes to it." at `println(words(conn))`. It should: `socket` names no socket (crates/nikaia-std/std.contracts, net section "`touches` says `socket` and never which socket ... a write orders against every socket touch"; touch.nika socket row; ADR-289 D6; ADR-281 D30, which refuses alias analysis to tell two handles apart). `send` reaches `socket write` (net::connect, Connection::write), `words` reaches `socket read`. The `@stream` walk adds nothing: `fn take(mut conn: net::Connection) -> i64 throws { return conn.read().len() }` called as `println(take(conn))` beside the same task also draws NK2104. A bare `conn.read()` in main only warns NK2127 because accounted_reduced (order.nika) leaves a std method call that reaches something unaccounted (ADR-async-v7 D4/D46, #3219), which is also by design.
Fixes: #3680
Pushed: none
Tests: probes only, on target/fast/nikaia built at HEAD 53e22a571: the Found probe gives NK2104; the plain-read twin gives NK2127; the user-fn read twin gives NK2104
Gate: green
Deviation: no known-defect test was committed, because the issue closes as by design (Done when, third branch)
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the suspected @stream walk over net::Stream::of (check_walks_resource_door) is not the cause, because a plain `conn.read()` inside a user fn draws the same NK2104; the refusal comes from the unnamed `socket` touch kind, which is by design (std.contracts net section, ADR-281 D30); broke I5: the Found named no ADR or section for its expected output
Comment: #3680 Closed as by design: `socket` touches name no socket (std.contracts net section, touch.nika, ADR-289 D6, ADR-281 D30), so a task that writes any socket orders against a statement that reads any socket. `fn take(mut conn: net::Connection) -> i64 throws { return conn.read().len() }` beside the same task also draws NK2104. The bare `conn.read()` twin only warns NK2127 because accounted_reduced in order.nika leaves std method calls unaccounted (ADR-async-v7 D4/D46).
Friction: scripts/probe.nika refuses a --file outside the working directory, so the probes ran with nikaia run in the scratchpad
Disk freed: none; target/nikaia-project-tests 756M, / 43G free
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01EPffhgskzGuiCAfdnXkWw9
Supervisor: 2026-12-19: accepted (by design: socket touches name no socket, ADR-281 D30; #3680 closed as not planned with the report's comment)
