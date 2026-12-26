1. **Most turns:** I can't give per-step counts because my early context was compacted. From what I kept, it was checker refusals in `publish.nika` (NK2105, NK1125, NK1106, NK1308), two wrong git command forms, and moving the content hash into `packages/nkpkg` so compiler and tool share it.
2. **Looked up:** base85n's address (my first guess was wrong; it is `github.com/keywan-ghadami/base85n`), which `std::fs` calls exist (no `remove_file`), and that the `registry_index_*` tests list the tool's sources by hand.
3. **Checks:** build, `lower-std` to its fixpoint, clippy, fmt and pre-push; at both settings the filters `publish_` (5 passed), `registry_index` (3), `a_package_by_git` (2) and `packages/nkpkg` (1); `nikaia build --locked` in both packages. I recall none as wasted. The base85n dry run never completed: it stopped at the missing `repository`, then, with fields added, at NK1383 (`src/main.nika:808`).
4. **One change:** have the brief run the issue's named real package through `nikaia build --locked` first; that would have shown at once that base85n cannot serve as the end-to-end proof.
5. **Issue lacked:**
   - `rules-gap`: no statement that base85n lacks `repository` and does not build with today's compiler.
   - `rules-gap`: no mention that `toml::read` cannot skip unknown keys, so manifests with `[allow]`, `[rust-library]` or `[features]` are refused.
   - `knowledge: Core | The builder container may lack ssh-keygen; I installed openssh-client with apt to run the signing tests.`
6. **Traps:**
   - `Fact: Core | A new source file in tools/registry/src must also be added to copy_tool in the three registry_index_* tests.`
   - `Fact: Core | git fetch URL refs/heads/* is an invalid refspec; fetch the tips by sha from git ls-remote.`
   - `Fact: Core | git push --repo=X REFSPEC reads REFSPEC as the repository; pass the remote as a positional argument guarded by process::is_operand.`
7. **Next builder:**
   - `Fact: Registry (new) | Publishing is tools/registry/src/publish.nika, called from main.nika; the shared hash is nkpkg::content_hash in packages/nkpkg, also used by project_git.nika (3f3af75c, dc160185, 2026-12-25).`
   - `Fact: Registry (new) | Check with target/fast/nikaia test --both-settings --project tests/compiler --filter publish_ (5 passed at dc160185, 2026-12-25), then --filter registry_index (3 passed).`
   - `Fact: Registry (new) | At dc160185 (2026-12-25) publish refuses packages with Nikaia dependencies (D17 not built), and no real package has completed a whole dry run.`
