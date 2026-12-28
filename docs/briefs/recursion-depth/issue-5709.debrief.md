1. **Cost:** the bootstrap cycle, run several times. I stopped it three times myself to add edits, and ran it once more to take `nikaia fmt` churn out of two files. Next came recording the known test's `.stderr`: I cut its summary line, and `--known` prints only the first line of the output.
2. **Looked up:** which function answers "does this type copy" (`check_core_call_on_clones`, `COMPARE_UNCOPIED`), that `channel::Sender` has its own `clone`, and every site that writes a `.clone()` help.
3. **Checks:** lower-std and fixpoint, cargo check, clippy, pre-push (three times), `unproved --check`, the specification example, `it` filtered (113 passed), the touched test programs. Wasted: the first pre-push, on a build I then changed, and the interrupted cycles. Clippy, `it` and the specification example ran before the fmt hunks were reversed; `lowered.rs` kept its hash, and I did not rerun them.
4. **One change:** builder.md should say to record a known defect's `.stderr` with `--bless` in a scratch package and never trim it by hand.
5. **Issue lacked:**
   - `rules-gap`: the other codes with the same help (NK2106, NK1331, NK2101, NK1131, NK1106) were not listed; the issue named NK2105 only.
   - `knowledge: Core | CheckState::never_copies in check_takes.nika says whether a type has no copy, and needs world.`
6. Traps:
   - `Fact: Core | A test's .stderr holds the whole output with the closing summary line ("2 type errors, ..."), so record it with --bless and do not trim it.`
   - `Fact: Core | nikaia fmt on check_takes.nika or check_values.nika also reformats code you did not touch (seen at e8c2a923, 2026-12-27), so read the diff before the bootstrap cycle.`
   - `Fact: Lowering | A comptime view pushed into a Vec[String] that goes to a function of another file can pass the checker and fail in rustc (NK1343); the cause is unknown.`
7. Work area:
   - `Fact: Hand-over refusals | The helps are written in check_takes.nika (NK2105, NK1331, NK2101), check_values.nika (NK2106) and check_core_leaves.nika (NK1131); a_copy_or writes the copy or the other way out.`
   - `Fact: Hand-over refusals | NK1106's help in way_out_of_a_mismatch (check_types.nika) still offers .clone() for a fs::File; it has no world and seven call sites outside itself (2026-12-27, b5efab79).`
