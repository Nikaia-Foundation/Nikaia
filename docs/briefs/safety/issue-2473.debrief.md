1. **What cost the most.** Two things. First, the blanket `Anywhere`→`Dir(".")` swap the issue prescribed: it broke `batch_auto_accept` through a symlinked `target/fast/nikaia`, and every literal site had to go back by hand. Second, `nikaia fmt` rewrote three whole files (tabs, rewrapped conditions), so I restored them and applied the edits again.
2. **What I had to look up.** That an `is_below(x.clone())` guard is not recognised. That `Dir(".")` refuses a literal reached through a symlink, and that `fs::exists` under `Dir` throws instead of returning false. That `{slot}` is an absolute path. That a relative program in `process::run` resolves against the child's `dir:` (ADR-243 D6 covers only bare names). That `bind` and `test` take `--project`.
3. **Checks.** `nikaia check` per script, the touched `tests/compiler` programs with `--both-settings`, and hand runs (tokens, where against the old version, proved, java_binding, page examples through `--project`) were all useful. Wasted: the first where_outline run (absolute path, then NK1154 on the list element) and the `fmt` passes.
4. **Change that would have saved the most.** builder.md: "`nikaia fmt` only files already in fmt shape; check `git diff --stat` after it, and in `scripts/` restore by hand if it rewrites the file."
5. **What the issue lacked.**
   - `wrong I5 | To build 1 says every reached Root::Anywhere becomes Dir("."), but a literal path through a symlink out of the checkout must stay Anywhere (D11 passes literals).`
   - `rules-gap | the issue did not say that proved.nika's caller drive.nika passes an absolute path, so the guard forces a change outside the 15.`
   - `knowledge: Core | a relative program path given to process::run with dir: resolves in the child's directory, so run with --project instead of dir:.`
   - `rules-gap | no probe shows that guarding probe.nika --file refuses the absolute scratchpad paths agents are told to use.`
6. **Traps the next builder will meet.**
   - Fact: Core | `path::is_below(x.clone())` proves nothing for NK1308: write `is_below(x)` on the name itself.
   - Fact: Core | `fs::Root::Dir(".")` refuses an absolute or symlinked-out literal path, and `fs::exists` under it throws instead of returning false: keep literal sites under `Anywhere`.
   - Fact: Core | `nikaia fmt` on an older `scripts/*.nika` can reformat the whole file to tabs: check `git diff --stat` before committing.
   - Fact: Core | a `{slot}` from scripts/slot.nika is absolute, so an `is_below` guard on `--in` refuses it.
