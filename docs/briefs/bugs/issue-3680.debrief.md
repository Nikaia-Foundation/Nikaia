1. **Most cost:** working out whether the NK2104 was by design took the most turns. I traced `touch.nika`, `std.contracts`, `check_walks.nika` and `order.nika` before finding the design paragraphs. `scripts/probe.nika` refusing a `--file` outside the working directory cost one extra turn.
2. **What I looked up:** the paragraph that says `socket` never names which socket (the net section of `std.contracts`, the socket row of `touch.nika`, ADR-281 D30). I also looked up why a `std` method call beside a task only warns NK2127 (`accounted_reduced` in `order.nika`, #3219). The issue named only `check_walks_resource_door`.
3. **Checks run:** the Found's probe, the plain-read twin and a twin that reads inside an ordinary function. The last one settled it. I also checked the binary against HEAD. None were wasted, and no build or `lower-std` was needed.
4. **One change:** a builder.md line like this would have saved the most: "Before treating a refusal as a defect, grep the touch kind in the header of `std.contracts`'s section and in `touch.nika`'s table; by-design limits are written there."
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (the `@stream` walk in `check_walks_resource_door`) was false, because a plain `conn.read()` inside an ordinary function draws the same NK2104.
   - `broke I5`: the Found named no ADR or section for its expected output. It assumed that two different sockets should not conflict.
   - `knowledge: Probes | NK2104 between any socket write and any socket read is by design, because touches name no socket (ADR-281 D30, std.contracts net section).`
6. **Traps for the next builder:**
   - `Fact: Probes | scripts/probe.nika --file refuses a path outside the working directory (e.g. /tmp/claude/...); run target/fast/nikaia run F.nika from the scratchpad instead.`
   - `Fact: Core | A refusal about a touch kind is by design when the kind's row in touch.nika says it names no parameter (socket, an unnamed lock); read that row before reproducing further.`
   - `Fact: Probes | A std method call made directly in a statement beside a task warns NK2127 instead of being checked (order.nika accounted_reduced, #3219); wrap the call in an ordinary function to see the real NK2104 check.`
7. **Work area:** `Fact: none` (no topic section was named, and I measured nothing).
