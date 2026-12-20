1. **Most turns:** finding where Kani actually runs. I looked for `kani-target` under `target/nikaia-project-tests` and found nothing. Only an `strace` showed it in `~/.cache/nikaia/test-places/<hash>/<n>-<name>/project/target/nikaia/build/kani-target`.
2. **Looked up:**
   - the generated workspace layout: each member's directory is `member.name`, its `[lib]`/`[[bin]]` path names the `.nika` file, and `gen/<crate>/<crate>.rs` holds the lowered Rust;
   - the driver already writes each member's lowered Rust before Cargo starts (`project_drive_drive_to`, the `members`/`rust` locals).

   The issue could have named both.
3. **Checks:**
   - Run: build, `lower-std` and its fixpoint, the 14 kani tests (twice: before and after), the by-hand `cargo kani` with an empty wrapper, clippy, `cargo fmt`, pre-push.
   - Wasted: the first by-hand `cargo kani`, piped through a grep that lost the verdict, so I ran it again into a file. The `find` searches for `kani-target` under `target/`.
4. **Change to builder.md:** say that `nikaia test` builds each program in `~/.cache/nikaia/test-places/<hash>/<n>-<name>/project`, not under `target/nikaia-project-tests`.
5. **What the issue lacked:**
   - `rules-gap`: no way to run Kani main here. It is not installed, and a git revision of Kani has no release bundle. The *Done when* asks for a hand run nobody can do in this environment.
   - `knowledge: Core | a nikaia test program builds in ~/.cache/nikaia/test-places/<hash>/<n>-<name>/project/target/nikaia/{build,gen}`.
6. Fact: Core | `nikaia test` builds each program under `~/.cache/nikaia/test-places/`, so its `Cargo.toml`, `gen/` and `kani-target` are there, not in `target/nikaia-project-tests`.
   Fact: Core | Kani main's setting (`RUSTC_WORKSPACE_WRAPPER=""`) can be tried on 0.68.0 by setting it by hand on `cargo kani`, since only 0.68.0 is installed.
7. Fact: Kani | `project_drive_cargo_kani` and `project_drive_kani_crate` in `project_drive.nika` write `build/kani-crate` (each member's Rust in `src/<crate>.rs`) and run `cargo kani` with no wrapper (b71a0536, 2026-12-20).
   Fact: Kani | `nikaia test --kani --project tests/compiler --filter kani`: 14 passed in a few minutes under Kani 0.68.0 (b71a0536, 2026-12-20); one test alone takes about 26 s.
