1. **Cost:** three compiler cycles. The second passed 10 minutes in a cold fixpoint `lower-std`. The third was only for the `warnings` census, which pre-push showed after the build. By hand, the most turns went on the static OpenSSL crash.
2. **Looked up:** how `NIKAIA_LINK` reaches the wrapper, the rustc store key, the `switched` text, `IoError::Outside` and raw-sinks D13/D14, and which libraries on the image lack an archive.
3. **Checks:** the two new tests (also on `$NIKAIA_OLD`), four neighbours, 17 `it` tests, the sqlite example, clippy, fmt, pre-push, fixpoint. Wasted: the first test run (plain-string braces, use after move) and the first full pre-push. Clippy and the `it` tests ran twice because of the late edit.
4. **One change:** builder.md should say to run `pre-push.nika -- --only warnings` on staged `.nika` files before the first build (I did not try `--only` with that step).
5. **Issue lacked:**
   - `broke I5`: what a replaced archive must do, and what a library with an incomplete `.pc` must do.
   - `broke I5`: step 2's message has no wording for a `pkg-config --static` that fails or gives a refused flag.
   - `knowledge: Core | rustc writes -Wl,-Bdynamic before -Clink-arg flags, so a static program's -lssl resolves to the .so unless -Wl,-Bstatic comes first.`
6. **Traps:**
   - `Fact: Core | A new NK1308 or NK1261 in a compiler .nika file turns pre-push's warnings step red though lower-std and the build show nothing, so check the census before the build cycle.`
   - `Fact: Tests and the gate | In a test that writes a child program as a plain string, write single braces, and bind maps.contains("x") to a name before printing it in the child's f-string.`
7. **Next builder:**
   - `Fact: Static link | The archive lookup and link flags are libraries_static_flags and as_static_rustc_args in libraries.nika; the static or dynamic choice is in project_drive_drive_to in project_drive.nika.`
   - `Fact: Static link | Archive path, length and time travel in NIKAIA_LINK_ARCHIVES into the switches file, build record and rustc store key (dbf8ee1a, 2026-12-22).`
   - `Fact: Static link | GNU ld needs the C archives in one group closed by -lgcc -lgcc_eh -lc, while rust-lld linked sqlite3 without it (by hand, 2026-12-22).`
   - `Fact: Static link | The two a_library_with* tests took 3.9 s together with nikaia test --filter a_library_with (2026-12-22, working tree before dbf8ee1a).`
