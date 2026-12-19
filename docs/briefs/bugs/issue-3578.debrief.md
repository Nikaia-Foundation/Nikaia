1. **What cost the most:** nothing much; the run took 4 tool calls. The only real step was finding which revision is pinned and its checkout path, then reading `validate` there.
2. **What I looked up:** the winnow-grammar pin and its checkout path, which the Core facts already give. I also checked whether winnow-grammar depends on simdutf8 (it does not) and confirmed that `checked-text` has it behind a `simd` feature. The brief could have said that the fix lives only in the external crate.
3. **Checks run:** grep of `Cargo.toml`, a read of `Stream::validate` at `9562bd0`, a grep for `from_utf8`/simdutf8 in winnow-grammar and the workspace, and the disk figures. None were wasted. I built nothing and ran no probe, since the fix lies outside the repository.
4. **One change that would save the most:** the driver should not hand a builder an issue whose suspected file is in winnow-grammar. It should route it to the supervisor, or say in the brief "fix lives in winnow-grammar: PR plus owner merge required, builder prepares the patch text only".
5. **What the issue lacked:**
   - `broke I9`: the issue's main step (a winnow-grammar PR merged by the owner) needs GitHub and the owner. The issue does not say so, and lists no builder part (the pin bump in both `Cargo.toml` files, the re-measure).
   - `rules-gap`: no rule tells the driver to file a performance finding in the performance lane rather than the bug lane. This one came in as a bug issue.
   - `knowledge: Core | winnow-grammar has no simdutf8 dependency; every UTF-8 check in it (rt/stream.rs validate, rt/bytes.rs, rt/reader.rs) is std::str::from_utf8.`
6. **Traps for the next builder:**
   - `Fact: Core | An issue whose fix lies in winnow-grammar cannot be finished by a builder (PR plus owner merge, pin only on its main), so report blocked at once with the patch described.`
   - `Fact: Core | The pinned winnow-grammar source is at /root/.cargo/git/checkouts/winnow-grammar-2e8b245304dcdf7d/<rev>/, where <rev> is the short rev in Cargo.toml.`
7. **Work area (Measuring / grammar engine):**
   - `Fact: Measuring | simdutf8::compat::from_utf8 returns the same valid_up_to/error_len as std, so it can replace Stream::validate's check with no change to its partial-window logic (read at winnow-grammar 9562bd0, 2026-12-19).`
   - `Fact: Measuring | The figures of #3578 (4,375,362 Ir for events.off against 1,406,607 for load.off, yaml large, 3fb10d8e) are the issue's own; this run did not measure again.`
