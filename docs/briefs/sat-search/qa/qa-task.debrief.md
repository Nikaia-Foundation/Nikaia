1. **Most time:** telling whether the red came from the lane or from `develop`: lane binary against `target/check-tree` probes, then the lowered text. The run was short (about $0.36 of the budget).
2. **Looked up:** that the driver keeps a built merged tree in `target/check-tree`, the lane binary in `target/bins/<sha>`, and the print branch in `emit_core_args.nika`.
3. **Checks:** the probes on both binaries and `nikaia lower` were all useful. No tests, clippy or pre-push ran, since nothing changed. The `git log -S'seen_through'` and `git worktree list` searches added little or only a path.
4. **One change:** the QA input should name the merge commit, the built merged binary's path and a pure-`develop` binary, if one exists.
5. `knowledge: Core | A red check for the mark can be reproduced without a build with target/check-tree/target/fast/nikaia, the driver's binary of the merged tree.`
6. `Fact: Core | Do not cd into target/check-tree: the harness then treats it as the session's directory, so call its binary by absolute path.`
   `Fact: Core | A local or parameter holding code and named print, println or eprintln is lowered as std's print (seen 2026-12-27 at be13ad238f; emit_core_args.nika matches the name without looking at the scope).`
7. `Fact: none`
