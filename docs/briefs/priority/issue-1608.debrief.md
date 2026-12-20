1. **Most turns:** few were lost. The two greps for `NK1394` printed 75 KB each, because the code shows up inside the very long Part III C.3 row and in lowered files. I also wrote the probe to `/tmp`, and `probe.nika` refused it, so I never saw the probe's output on today's compiler.
2. **Looked up:** whether the reserved code was still free (it wasn't). Nothing else was needed before the block.
3. **Checks run:**
   - Binary age against HEAD.
   - A grep for `NK1394`.
   - `git log -S` to find the commit that took it.
   - The probe, which was wasted because of the path rule.
   - A `slen` branch lookup, wasted: the study branch isn't local.
4. **Change that would save the most:** before queueing an issue, the driver should check its reserved NK code with `git grep '"NKnnnn"' crates/`. It could also list reserved codes in one tracked file that builders consult before picking a new code. Either would have stopped this run before it started.
5. **Issue:**
   - `wrong I?`: the reservation says NK1394 is free, but bebe05e18 (#3823) took it on 2026-12-15. In my report I filed this as `broke I3`, but I never checked what I3 says, so that rule number is unverified and the supervisor should map it to the right rule.
   - `rules-gap`: no rule asks an issue to restate that its reserved code is still free at queue time.
6. Facts:
   - `Fact: Core | scripts/probe.nika -- --file F refuses a path outside the working directory; write probes under target/ or a scratch dir inside the checkout.`
   - `Fact: Core | grep an NK code as '"NKnnnn"' in crates/nikaia-compiler/src/*.nika, not across docs/specification, where one C.3 table row floods the output.`
7. `Fact: none`
