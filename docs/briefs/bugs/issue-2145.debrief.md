1. **What cost the most:** following the call path from `main.rs` through `single_file`, `explained` and `packages_of_file` to `project_tests_program_manifest`. That took about 6 reads. Running `nikaia test` on the probe settled the question in one turn, so I should have run it first.
2. **What I looked up:** the location of `project_tests_program_manifest` and of the manifest text `nikaia test` writes (`project_tests.nika` lines 895 and 1057), and ADR-269 D22. The issue could have named all three.
3. **Checks run:** the probe with `check` on `src/main.nika` and on `tests/other.nika`, `nikaia test` on the probe package, greps of the spec and ADR-403, and the disk figures. The bare `check` with no file argument was wasted (it only printed a usage error). Nothing was built.
4. **One change:** a To-build item for any Found that cites a second command as its reference: "run the named reference command (`nikaia test`) on the same probe first; if it refuses too, the expected result has no basis and the issue is a decision."
5. **What the issue lacked:**
   - `wrong I5`: "as `nikaia test` does" is false, since `nikaia test` gives the same NK1341.
   - `wrong I7`: the suspected `project.rs` member resolution is not the cause. A test program's manifest names only the package, by construction (#972).
   - `broke I6`: no ADR is cited for the expected result. ADR-269 D22 is silent on the package's dependencies, so this should have been filed as `decision`, not `ready`.
   - `broke I5`: the probe was prose, not files written out whole; I had to rebuild the manifests by guessing.
6. **Traps for the next builder:**
   - Fact: Core | `nikaia` is not on PATH in the builder shell: call `target/fast/nikaia` or `$NIKAIA_OLD` (`nikaia run scripts/where.nika` failed with "command not found").
   - Fact: Probes | A test program `tests/NAME.nika` is built under `project_tests_program_manifest` (`project_tests.nika`), which depends only on the tested package and not on that package's `[dependencies]`, for `check` and `test` alike.
7. **Work area:** Fact: none. I measured no figures and the brief named no topic section.
