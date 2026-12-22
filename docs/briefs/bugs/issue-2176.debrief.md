1. **Most cost:** finding out whether the #1278 trace already exists. Nothing said so, and I needed three grep and `git log` rounds to rule it out. Smaller costs: picking the right I-rule for `Issue:` and remembering not to write `Fixes: none`.
2. **Looked up:** where the memo sites are now (the line numbers have moved since the Found), and which issues.md rule covers dependencies (I4, not I3). The brief could have handed me the I4 text and whether #1278 had landed any code.
3. **Checks run:** a grep of the memo sites (useful: it confirmed none had moved into Nikaia), `git log --grep` for 1278/trace (useful: it settled the block), a trace grep in the compiler sources (useful), the disk figures (required). None wasted. No probe or build was needed.
4. **One change:** when an issue's "Done when" names another issue's artefact ("the trace of #N"), `agent.nika` should treat that `#N` as a dependency and block before starting a builder.
5. **What the issue lacked:**
   - `broke I4`: it never says `Needs #1278`, although its "Done when" depends on #1278's trace.
   - `broke I8`: "the trace of #1278 records them" can't be checked while that trace doesn't exist.
   - `broke I11`: it lists no files expected to change on the Nikaia side (which `.nika` the memos move into).
   - `wrong I4a`: the Found's line numbers are stale (`parser/mod.rs:372` is now 392).
6. Fact: Core | An issue whose "Done when" names another open issue's artefact is blocked even without a `Needs #N` line; check whether that artefact exists in code (`git log -400 --grep=N`, grep the sources) before planning.
7. Fact: CI and caches | The host memos of lowered results are `Parsed::bounds_beside` (`crates/nikaia/src/parser/mod.rs:392`), `METHODS` (`text_tiers.rs:148`) and `REMEMBERED`/`AHEAD`/`DEFAULTS`/`KNOWN` (`comptime_run.rs` lines 428/826/883/900), read 2026-12-12 on develop da5d20ea4; on that commit the per-file lowering trace of #1278 does not exist.
