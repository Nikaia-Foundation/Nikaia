1. **Most turns:** working out which ADR-374 decisions #743 had actually built. Only the commit stats and two probes showed that D1/D3/D6 were built and D2, D4 and D7 were not. The run was short, about 12 calls.
2. **Looked up:** the ADR-374 decision list, which #743 commits landed and what they contain (`text_pos.rs`), and where yaml's byte cuts live (`packages/yaml/src/main.nika`, lines 2828–3024). All of it could have been handed over as "D1/D3/D6 built, D2/D4/D7 open".
3. **Checks:** the binary freshness check (useful; the build turned out to be a no-op), the issue's probe (decisive), the `forward`/`Cursor` probe (useful, though the `Cursor` half failed on a missing `use std::text` and proved nothing), the grep for `Fixes #743`, and reading the ADR. None of these was wasted.
4. **One change:** when a supervisor unblocks an issue on another issue's partial result, the unblock comment should list which ADR decisions are built and which are still open. Here it should also have checked that the issue's own probe needs only the built ones.
5. **Issue gaps:**
   - `wrong I7`: the unblock comment says the positions come from the grammar, but grammar positions over text (D7) are not built, and yaml's `fold` takes no grammar position at all.
   - `broke I5`: the expected output depends on `find` giving a `Match` (D2), and the issue never says that this is still #743's open item.
   - `rules-gap`: no rule makes an issue that waits on a partly built dependency name which of its decisions it needs.
6. **Traps:**
   - `Fact: Probes | text::Cursor needs 'use std::text', and a text 'find' still gives i64? (ADR-374 D2 not built), so a probe using m.start of a text find fails with NK1245, not a missing method.`
   - `Fact: Core | A run unblocked on a 'Part of #N' result should check, before planning, that every ADR decision its probe uses is built in std.contracts (grep the method name).`
