1. **Most cost:** almost none. Five tool calls took me to `Result: blocked`. The only real judgement was this: the fix for #4150 ("A WebAssembly library comes with <package>.js and <package>.d.ts", Fixes #4150) is on local `develop`, but the prompt's state list says #4150 is open. I followed the state list.
2. **Looked up:** nothing beyond the brief. I ran one `git log --grep` to see whether the dependency's fix had landed.
3. **Checks:** I ran `git log -400 --grep`, `git branch --contains` and the disk figures. None was wasted. The `branch --contains` call was only to explain the blocked result in the report's `Body:`.
4. **Change that would save the most:** the driver should hold back an issue while a `Needs #N` is open. It can see #4150's state, so it should not have started this run at all.
5. **What the issue lacked:**
   - `complete`. The issue holds its dependency, probe, governing ADRs, files and limits, and a ruled-out path.
   - `rules-gap`: no rule says what to do when the dependency's `Fixes #N` commit is on local `develop` but not yet pushed, so the issue is still open. I treated it as open.
6. `Fact: Core | A dependency whose Fixes #N commit is on local develop but still open in the prompt's state list counts as open: report blocked with Needs: #N and let the driver run it again once the push closes it.`
7. `Fact: none` (the brief named no topic section; WebAssembly library work, #4150/#4239, opens a new one on the first real run).
