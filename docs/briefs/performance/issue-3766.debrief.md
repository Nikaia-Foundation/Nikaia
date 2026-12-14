1. **What cost the most:** confirming the issue's premise. The issue says `out_whole_begin` and `out_whole_end` exist in `io.rs`; a plain grep found neither. Then a `git log -S` call ran past the 120 s tool timeout. The `git log -- io.rs` call before it is what showed the revert 630574ef4.
2. **What I had to look up:** ADR-output-buffering-v1 D5.3 and the `whole` example in `30-nikaia-tooling.md`. The brief could have pointed to both. The other thing I had to find was that 0ac3e6aa0 is no longer on `develop`.
3. **Checks run:** the binary-against-HEAD check, `git log --grep='#3766'`, greps, one probe of the trailing-lambda shape, and the cache and disk figures. The only wasted one was `git log -S` with no path filter, which went to the background.
4. **One change that would save the most:** the driver could check whether a commit an issue cites as "built" has since been reverted (`git log --grep="This reverts commit <sha>"`). It could also treat a "#N is built" premise with #N still open as a dependency on #N.
5. **What the issue lacked:**
   - `wrong I7`: the Problem says the per-thread buffers of #3495 (0ac3e6aa0) are built and that `io::out_whole_begin`/`out_whole_end` exist. 630574ef4 reverted that commit, and neither function exists.
   - `broke I3`: #3766 depends on the open #3495 but never writes `Needs #3495`, so the driver queued it.
6. **Traps for the next builder:**
   - Fact: Core | A commit an issue cites as built may have been reverted; `git log --oneline -- FILE` shows a "back out"/"This reverts" commit faster than `git log -S`, which passes the 120 s tool timeout on this repository.
   - Fact: Scripts | A method taking a trailing lambda (`o.whole fn { print(..); println(..) }` over `fn whole(ref self, body: fn() throws) throws`) parses, lowers and runs (probe at 950d7e508, 2026-12-14).
7. **For the next builder in this area:**
   - Fact: Output buffering | `develop` holds the one process-wide stdout buffer behind `out_lock`, with `out_written`, `out_append`, `out_point`, `out_flush` and `out_set` in `crates/nikaia-std/src/io.rs` (950d7e508, 2026-12-14). The per-thread version 0ac3e6aa0 was reverted by 630574ef4 because tasks' output order broke across join.
