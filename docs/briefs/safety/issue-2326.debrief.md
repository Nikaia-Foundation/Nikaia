1. **Most time:** the build cycle (`lower-std`, then the build, then `lower-std` again), which I waited on once in the background. After it, the issue's probe failed on a different error (#2328, the f-string's type). That cost three probes to find a test form that works today.
2. **Looked up:** how to write a `fs::Path` from text (`let here: fs::Path = "."`; the issue's `fs::Path(".")` doesn't appear in `paths.nika`). Also the name of the file-reading function (`fs::read_to_string`; `read_text` doesn't exist) and that `trusted` is written without a `name:` label. And the one existing test that used `.path()` with `??`.
3. **Checks:** build cycle, the new test (new and old binary), the existing root test, `cargo fmt --check`, clippy on `nikaia-std`, pre-push. Wasted: two probes with a wrong function name and a wrong argument form.
4. **Change that would save the most:** before an issue is filed, run its *Done when* probe against the planned fix, or at least type-check the remaining expression. That would have shown the #2328 dependency up front.
5. **What the issue lacked:**
   - `broke I5`: the *Done when* probe can't pass until #2328 is fixed, yet the issue lists #2328 as out of scope rather than `Needs #2328`.
   - `wrong I4`: "`fs::Path(".")` (the form the file uses)": `paths.nika` has no such form, and the working one is a `fs::Path` annotation on a text literal.
   - `broke I8`: the existing test `a_root_for_a_walked_directory_keeps_its_names_inside` depends on the old type (`?? return`, `Anywhere: null`), and the issue doesn't name it.
6. **Traps:**
   - Fact: Core | An f-string with a `fs::Path` hole has type `fs::Path`, not `String`, so it can't go into a `Vec[String]` argument such as `process::run`'s (#2328).
   - Fact: Core | A text literal becomes a `fs::Path` only where the type asks for one (`let p: fs::Path = "."`); no `fs::Path(...)` constructor appears in the std sources.
