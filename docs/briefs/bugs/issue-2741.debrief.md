1. **Most cost:** almost nothing. The one wasted turn came from `probe.nika --file` refusing the scratchpad path, so I had to copy the probe under `target/` and run it again.
2. **Looked up:** only where the winnow-grammar pin sits (`Cargo.toml:34`, rev a310181) and whether a later commit had moved it (`git log --grep`). The supervisor's comment already gave the cause and the order, so I read no ADR or language section.
3. **Checks:** the staleness check of the binary, one probe run and the disk figures. None was wasted. I skipped rebuilding because the one newer commit is an emitter change and the fault is in the external crate.
4. **One change:** the driver should not hand a builder an issue whose comment says "the supervisor builds it", or that waits for an open issue ("comes after #2417"). Failing that, the brief should say at the top that the issue is blocked or belongs to the supervisor.
5. **What the issue lacked:**
   - `broke I9`: the fix lives in an external repository that only the supervisor can change, yet the issue was queued `ready` for a builder.
   - `rules-gap`: "it comes after #N" in a supervisor comment is not in the dependency words the driver reads (`After #N`, `Needs #N`, ...), so the issue ran while #2417 was open.
   - `wrong I9`/`I6`: the `Needs:` line still names #2735 (closed), while the real wait, #2417, appears only in the comment's prose.
6. **Traps for the next builder:**
   - Fact: Probes | `nikaia run scripts/probe.nika -- --file F` accepts only a relative path below the working directory, so copy a scratchpad probe under `target/` first.
   - Fact: Core | A fault traced into winnow-grammar (`winnow-grammar-macros/src/codegen/*.rs`) cannot be fixed in this checkout; it needs a supervisor change upstream plus a new pinned rev in the root `Cargo.toml`.
7. **For the next builder in this area:**
   - Fact: Grammar streams | The issue's probe (`Words::items` kept with `.clone()`) still gives NK1343 "borrowed data escapes outside of closure" (2026-11-30, HEAD fbf32d15f, pin a310181); recheck it once the pin moves past a310181.
