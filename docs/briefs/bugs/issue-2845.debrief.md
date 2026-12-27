1. **Most turns or time:**
   - The bootstrap. Removing the `?.clone()` workaround in the same cycle as the fix broke `cargo build`, because the old binary lowered std without the fix. It took two cycles.
   - Probe shapes that passed only by accident. `q2` worked because an inner map `get` had already set the sticky `read_a_map` flag. The let-bound forms (`bound`, `typed`) I found only after the interruption.
   - The touched-test run in the foreground was killed (exit 137).
2. **Lookups the brief could have handed me:** where a plain `Vec::get` gets copied out (`copied_walks` in `check_core_method.nika` around line 942), and the `let` view logic in `check_core_stmt.nika` (`of_a_map`, `map_views`).
3. **Checks:** probes q2–q7 and m1–m3, the touched tests (113, then the 2 `let` ones), both new tests with `--both-settings`, the fails-before run on `$NIKAIA_OLD`, the fixpoint md5, clippy and pre-push.
   - Wasted: the first 113-test run. It ran while my `lower-std` cycle was rewriting lowered files, so `lowered_digest_names_its_set` and `drive_cleanup` went red for nothing.
4. **One change that would save the most:** the brief's probe matrix for a `?.` link should list each binding form: `return`, untyped `let`, typed `let`, behind `??`, a `Vec?` receiver and a map receiver.
5. **What the issue lacked:**
   - `wrong I7`: the issue suspected only the tuple case, but every `?.get` link was missing its mark as a map or list read.
   - `knowledge: Lowering | a std workaround that a compiler fix makes unneeded is removed in a second cycle, after a build that contains the fix.`
6. **Traps:**
   - `Fact: Core | Removing a std workaround in the same lower-std as the compiler fix breaks cargo build, because the old binary lowers it without the fix; lower and build with the workaround first, then remove it and cycle again.`
   - `Fact: Core | Do not run tests/compiler tests while a lower-std cycle runs: lowered_digest_names_its_set and drive_cleanup go red for nothing.`
   - `Fact: Lowering | A probe can pass only because state.flow.read_a_map is sticky (set by an earlier map get in the same expression), so test each receiver kind on its own.`
7. `Fact: none`
