1. **Most cost:** almost nothing; it took four calls. The only open question was whether #4150 was really open. Its fix carries `Fixes #4150` in the local `git log`, but the commit is only on `queue/wasm`.
2. **Looked up:** nothing beyond the brief. I checked where the #4150 commit lives with `git branch -a --contains`.
3. **Checks:**
   - Run: read the brief, `git log --grep='#4150'`, read the message of the fix commit, and `git branch --contains` on it.
   - Wasted: none. I ran no probe, since the dependency rule comes first.
4. **One change:** the driver should not queue an issue whose `Needs #N` is still open in its own state list. #4239 says `Needs #4150` in its first lines, and the prompt lists #4150 as open, so this run was certain to end blocked. A filter in `agent.nika` or the driver would have saved the whole run.
5. **What the issue lacked:** `rules-gap`: no rule tells the driver to hold an issue back while a `Needs #N` dependency is open in the same lane's queue, even when its fix is already committed on `queue/<lane>`. The issue itself is complete.
6. Fact: Core | A dependency whose `Fixes #N` commit shows in the local `git log` but is not on `origin/develop` (check with `git branch -a --contains SHA`) is still open, since the prompt's state list rules; report `Result: blocked` with `Needs: #N`.
7. Fact: WebAssembly libraries (new) | #4150's `.js`/`.d.ts` generator is `crates/nikaia-compiler/src/cexport_wasm_js.nika`; its `CxIn::Callback` arm writes the `does not cross yet` TypeError (#4239), and the other hosts' working arms are in `cexport_node.nika`, `cexport_python.nika` and `cexport_java.nika` (2026-12-20, e4032d51a, read from the issue, not measured).
