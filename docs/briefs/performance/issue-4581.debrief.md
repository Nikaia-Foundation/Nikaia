1. **What cost the most:** very little. Most of the turns went to proving a negative: that no warning code is reserved anywhere. That took greps of `docs/supervisor.md` (the rule text and the lane descriptions), the brief, the ADR and the code table in the specification.
2. **What the brief could have handed me:** the code block, or a plain statement that none is reserved. It also could have said that ADR-static-link-v1 D3 had already been rewritten as the manifest key `[build] link = "dynamic"`, which I found by reading the ADR and the issue comment.
3. **Checks run:** the greps for a reserved code, reading the ADR, and `ls` for `libz.a`. Nothing was wasted, and there was no build or test because the run blocked before the first edit.
4. **Change that would save the most:** when an issue's *To build* says "the code the brief reserves", `scripts/agent.nika` should refuse to queue it unless the brief names an NK code. The block would then show before any agent starts.
5. **What the issue lacked:**
   - `broke I9`: step 2 relies on a reserved code that no brief or document provides.
   - `wrong I6`: step 3 (`--link-dynamic` in `main.rs`) contradicts ADR-static-link-v1 D3 as accepted (manifest `[build] link = "dynamic"`, built in 641349b2b). The issue's own comment says so, but *To build* was never updated, which also breaks I13.
   - `knowledge: Core | the CI and this checkout hold /usr/lib/x86_64-linux-gnu/libz.a, so zlib is a usable static-archive test library.`
6. `Fact: Core | Lane NK blocks are not listed in docs/supervisor.md (only the rule that one is reserved); a brief naming no code means blocked, so grep the brief for NK[0-9]{4} first and stop there.`
7. `Fact: Static linking (new) | ADR-static-link-v1 D1 and D3 are built in crates/nikaia-compiler/src/project_drive.nika (project_drive_static_libc, [build] link); D2's archive lookup belongs in libraries_link_flags in libraries.nika; libz.a is at /usr/lib/x86_64-linux-gnu/libz.a (2026-12-22, HEAD 3d56fdc5c).`
