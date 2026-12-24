1. **Most cost:** finding out that the two open sites were already fixed. I had to compare the issue against `git log` and the lowered output. That took about 10 turns, plus one grep that ran into `packages/logic/target` and returned 13 MB.
2. **Looked up:** the commits that fixed the issue's open items. One was "A text formatted only to be compared is checked in place, not built" (Fixes #2405). The other was "mut on one name of a tuple pattern" (Fixes #1133). The issue's last comment still listed both as open, and the brief named neither.
3. **Checks:** `git log --grep` for #2382, #1133 and #2385 was useful. `where.nika` on `bounding_in_elements` was mostly wasted: its NK1308 warnings buried the answer. Reading `lowered/bounds_walk.rs` and `logic_lia.nika` settled both sites. I ran no build and no tests because nothing changed.
4. **Brief change:** before queuing a rerun, the driver should list commits since the last run that touch the issue's named sites or its related issues. Matching on `#N` only misses them; #2405 never named #2385.
5. **What the issue lacked:**
   - `broke I13`: no comment on #2385 said that #2405 had taken over the `bounding_in_elements` site, so the issue's state was stale.
   - `rules-gap`: no rule asks a split-off issue (#2405) to comment on its parent when it closes.
   - `wrong I5`: the issue still read "waits for #2382" through driver comments after the supervisor had unblocked it. The dependency wording conflicted with itself.
6. Fact: Core | A plain `grep -rn` over `packages/` also searches `packages/*/target/nikaia/cache` and floods the output; add `--include='*.nika' --exclude-dir=target`.
   Fact: Core | Before building an item an earlier run left open, grep the lowered output or the source of the named site: a split-off issue may have fixed it without naming the parent.
   Fact: Core | `scripts/where.nika` prints its own NK1308 warnings first; pipe it through `grep -E '^(def|calls)'`.
7. Fact: Performance (allocations) | Compiler-side allocation fixes live in `emit_core_args.nika` (`emit_arg_lent_text_bytes`, `emit_format_compared`), `emit_text.nika` (`format_compared_check`) and `emit_stmt.nika` (`emit_stmt_for_grown`); on 2026-11-22 at a872394b4, the lowered compiler still had about 60 `.contains(&format!(…))` sites, mostly set or map lookups of joined keys (pattern 2, "looked up"), which no lowering covers yet.
