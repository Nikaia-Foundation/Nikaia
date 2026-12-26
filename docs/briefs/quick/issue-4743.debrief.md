1. The most time went to two build cycles. The second was needed only because I found `fs::Mapped` after the first build; its first probe had a syntax error that I left unfixed. About eight probes also failed on my own mistakes (`Bytes("abc")`, `4u8`, `ref [u8]`).
2. I had to look up where `extend` is typed and lowered: `slice_extends` is set in `check_core_method.nika` and `check_core_call_on.nika`, and read in `emit_core_calls.nika`.
3. I ran the probes, the old-binary run, the `extend`/`append`/`bytes` filters, the `lower-std` fixpoint, fmt, clippy and pre-push. Wasted: one test round, because `nikaia test` has no `--skip`; one clippy run whose output I had cut at ten lines; and `nikaia fmt` on `emit_core_calls.nika`, which I had to undo.
4. Correct `builder.md`: it tells builders to add `--skip` to `nikaia test --filter`, and that flag is refused. It should also say to repair every failed probe before the first build.
5. What the issue lacked:
   - `rules-gap`: it named only `Vec[u8]`; `HashSet[u8]`, `BTreeSet[u8]` and `fs::Mapped` failed the same way.
   - `knowledge: Lowering | A list's extend is copied in one run where the checker puts its argument into slice_extends; anything else must be an iterator in Rust.`
6. Traps:
   - `Fact: Probes | Bytes("abc") is refused with NK1102; write "abc".bytes for a Bytes, and "abc".bytes.clone() for an owned one.`
   - `Fact: Probes | nikaia lower and the probe files land in the current directory, so a probe script must cd to the scratchpad itself, or it litters the repository root.`
   - `Fact: Core | nikaia test takes no --skip (refused as an unexpected argument, 2026-12-24); use --filter alone.`
   - `Fact: Core | nikaia fmt on emit_core_calls.nika rewrites about 1400 lines (2026-12-24, #4100), so format a scratch copy and take over only your own hunk.`
7. `Fact: none` (no topic section named).
