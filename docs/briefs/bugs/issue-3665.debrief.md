1. **What cost the most:** the build cycle, which ran about 10 minutes. On top of that, `nikaia fmt` of the whole `type_rules.nika` rewrote 66 lines I hadn't touched. I had to write a script to rebuild the file from HEAD plus my lines only, then run `lower-std` again.
2. **What I looked up:** whether the type-rule walk can see `std` signatures at all. It can't: it runs right after the parse. I also checked whether any `std` free functions take `mut` parameters (some do, per `std.contracts`) and whether `nikaia.proofs` goes in the same commit (the lookup says it does). The issue could have named `tr_changed_outside` and `tr_readers_of` directly; I found them with one grep.
3. **Checks:** run on the old and new binary, I used the probe, the new test in both settings and the type-rule filter tests. I also ran pre-push with expectations, clippy and the `lower-std` fixpoint. Running fmt over the whole file was the wasted one, since it forced the restore.
4. **One change:** the cycle command in `builder.md` should say: "never `nikaia fmt` a whole compiler `.nika` before the cycle; format only your new lines by hand until #4100 lands".
5. **What the issue lacked:**
   - `knowledge: Core | the type-rule walk (`tr_changed_outside`) runs right after the parse with no `std` signatures, so only builtins and functions in the same file can be judged by their parameter modes.`
   - `broke I7`: the issue named no cause and didn't mark one as `suspected` or `traced`.
6. **Facts:**
   - `Fact: Core | `nikaia fmt` of a pre-#2976 compiler `.nika` rewrites dozens of unrelated lines; rebuild the file as HEAD plus your edits by script before committing, instead of hand-picking hunks.`
   - `Fact: Core | after `lower-std` on a changed compiler `.nika`, `nikaia.proofs` changes too and goes into the same commit.`
7. **Same work area:**
   - `Fact: Ledger and bounds proofs | the type-rule walk that decides whether a rule is a fact at a method's entry (ADR-369 D3) is `tr_changed_outside` in `crates/nikaia-compiler/src/type_rules.nika`; a callee judged read-only there is `tr_readers_of` (file functions) or `tr_prints` (print builtins, from ece8d35f, 2026-12-19).`
