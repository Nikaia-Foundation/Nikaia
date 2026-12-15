1. **Most turns: the migration.** `nikaia fix` also applies NK1350 (`.clone()`) and NK1354 (`.count()`), and you cannot pick one code. I needed a snapshot, a diff script that keeps only the NK1301 edits, hand-applied lines, and two restores after mistakes (running `fix` twice, and an aborted script that left whole-file `fix` output behind). Directory runs took about 3 minutes each.
2. **What I looked up:**
   - where NK1301 lives (`check_core_method_called` and `check_values.nika`);
   - the edit model (`chars_renamed` and `CheckEdit`);
   - that `lower-std` stops at the first refused dependency (`packages/logic` before std);
   - that refusal tests need `--bless-stderr` or an existing `.stderr`.
3. **Checks:**
   - Useful: `lower-std` and the fixpoint, the filtered `tests/compiler` runs, `tests/language` nullable, `it handed_over::`, clippy, fmt, pre-push, and the fails-before check on the old binary.
   - Wasted: one test run that only showed expected re-bless failures (filtering first to the `.stderr` tests would have saved it), and one `fix` pass on files already fixed.
4. **One change that would have saved the most:** put a migration recipe in the brief for a widened refusal: a `fix --only NKxxxx` flag, or the scratch script. It should also say that "drop the call" is not neutral for a lent view, which needs `.clone()`.
5. **What the issue lacked:**
   - `wrong I7`: D1 says that dropping `.to_string()` changes nothing a program prints. But a lent element pushed or returned was owned through `.to_string()`, so dropping it draws NK1104/NK1102 and needs `.clone()`.
   - `rules-gap`: no list of the refusal tests whose `.stderr` a widened rule changes. Five needed a re-bless.
   - `knowledge: Lowering | lower-std reports only the first refused dependency, so a migration needs several runs (packages/logic, then std).`
6. **Facts for the next builder:**
   - Fact: Core | `nikaia fix PATH` applies every fix-able warning (NK1350, NK1354, ...), not only the code you migrate, so diff against a snapshot and keep only your code's edits.
   - Fact: Core | A file that fails its check is skipped by `fix` ("not fixed: its check has errors"), so look at it by hand (examples/foreign-runtime, benches/lowering/source.nika).
   - Fact: Syntax gaps | `let r = s.replace(a, b).trim(); return r` passes the checker and fails in rustc ("cannot return value referencing temporary"); it is reported as a Found, so keep `.clone()` there.
