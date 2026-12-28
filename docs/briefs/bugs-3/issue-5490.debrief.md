1. **Most cost:** finding that the mechanism the issue extends (`dropped_views`) is not on this lane. The probe matrix came first, then a fetch and a `git log --all`. Reading the full registry diff (about 880 lines) was the largest single read.
2. **Looked up:** where the fix for #5467 sits (133c2d014a on `queue/registry` and `queue/26.12-17h`), and how `text_tiers.nika` and `check_expect.nika` treat a field that holds both kinds of text. The brief could have given the first.
3. **Checks:** about 28 probe runs on HEAD's binary, with no build and no test. Two probes were wasted on my own slip (`.len()` on text, NK1383) and rerun. The matrix was not needed to see the block, but it is in the report for the next run.
4. **One change:** in `builder.md`'s blocked check, add: "an issue filed from another issue's run depends on that issue: if `Filed by the driver from the run of #N` names an open `#N`, run `git log --all --grep='#N'` and check that its commit is on HEAD before probing". The driver could do this itself and hold the issue.
5. **What the issue lacked:**
   - `wrong I7`: it says `tier_struct_field` marks a dropped view in a struct handed back. That is true only on registry's tree; here that struct is NK1343 too.
   - `rules-gap`: no `Needs #5467` line, and no word on which branch or commit the Found was observed.
   - `broke I7`: the other forms were not run (push, list, assignment, nested struct, variant part, `??`, `if`), and they fail too.
6. **Traps:**
   - Fact: Core | An issue filed from another lane's run may describe code that is only on that lane's queue; `git log --all --grep='#N'` and `git merge-base --is-ancestor SHA HEAD` settle it before any probe.
   - Fact: Probes | `text.len()` in a probe is NK1383; write `.bytes.len()` or compare the text itself.
7. **For the next builder here:**
   - Fact: Text tiers (new) | A view of dropped text in a mixed `String` field is let through by `expect_kept` (`check_expect.nika`, `field_either`); 133c2d014a adds the `dropped_views` mark it asks, set in `text_tiers.nika` (read 2026-12-26).
   - Fact: Text tiers (new) | `show(Made { name: text(3).trim() })` runs today beside a real view, so marking every struct literal would newly refuse it (probe on 9646aaccd6, 2026-12-26).
