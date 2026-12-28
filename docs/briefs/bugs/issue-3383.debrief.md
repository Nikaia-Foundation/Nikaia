1. **Most turns:** two fix attempts that built cleanly but did not work. First I typed the local through `rsrc_local_type`, but the NK2302 pass (`rsrc_findings`) got an empty `lets` map. Then the type still did not arrive, because `tier_written_type` drops qualified names like `text::Match`. Each wrong guess cost a full lower-std/build cycle. An annotated `let k: text::Match` probe was what pointed me at the type.
2. **Looked up:** where NK2302 is raised (`rsrc_findings` → `rsrc_solve` → `rsrc_report`) and #3166's `rsrc_library_position`. I also traced how a local's type reaches `flow.annotated`, and that the findings pass is called from Rust (`host.rs` → `views.rs`) with no let types.
3. **Checks:**
   - Run, all needed: the old-binary probe matrix (it showed `Pos?` already passing on develop), the cycle plus the lowered-file fixpoint, the new test with `--both-settings`, and nine neighbouring filters (`views_`, `hands_back`, `text_pos_`, …).
   - Also run: clippy, the `it` test `stored_views`, and pre-push.
   - Wasted: `cargo test --lib views` (the module has no unit tests) and one full cycle on the first fix, which never had a chance to work.
4. **One change:** builder.md's matrix rule should have one more line: "for a view-pass false refusal, probe with both a literal and an owned `String` source, and with a parameter versus an unwrapped local". That would have found the failing shape at once.
5. **What the issue lacked:**
   - `wrong I5`: the issue's NK1104 probe (`text::Pos?`) passes on develop. The failing shape is `text::Match?` + `??` + owned `String`, and it gives NK2302.
   - `broke I7`: the cause was unmarked, and the real cause was that the local's type never reaches the pass.
   - `knowledge: Lowering | the views findings pass gets its let types only through CheckWalkedPasses::view_findings, which is fed from Rust (host.rs → views.rs)`.
6. **Traps for the next builder:**
   - `Fact: Core | a view-pass probe passes with a literal text where an owned String from a function fails; probe both before concluding a shape works.`
   - `Fact: Lowering | text_tiers tier_written_type returns null for qualified names (text::Match), so a local's library type reaches views' flow.annotated only via ResultSrcFlow::library (#3383).`
   - `Fact: Core | scripts/probe.nika refuses a file outside the working directory; copy probes under target/<name>/.`
7. **Work area (views result-source pass):**
   - `Fact: Views | rsrc_* in crates/nikaia-std/src/compiler/views.nika raises NK2302; rsrc_findings now gets let types through check_walked.nika view_findings (2026-12-12, commit 7dd2453c).`
   - `Fact: Views | neighbouring tests: nikaia test --both-settings --project tests/compiler --filter views_ (88 pass) / hands_back (29) / text_pos_ (13) (2026-12-12, commit 7dd2453c).`
