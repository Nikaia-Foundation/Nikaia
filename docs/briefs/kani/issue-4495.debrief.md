1. **Most time:** the CBMC runs themselves. The unlimited-stack run of the original harness took 20 minutes, and an 11-minute second unlimited run on the bisect harness only repeated what the first had shown. Setting up a scratch nikaia-std copy also cost three turns: it inherits workspace dependencies, so it needs a trimmed workspace root beside it.
2. **Looked up:** how to run Kani on one program (`nikaia test --kani` needs a project with both `src/` and `tests/`), where `cargo kani` is invoked (`project_drive_cargo_kani`), the CBMC binary path (`/root/.kani/kani-0.68.0/bin/cbmc`), and ADR-proof-kani-v1 D4 amendments 3 and 6, the precedent for stdout's fix. None of this was in the brief, and the lookup has no Kani section.
3. **Checks run:** the reproduction; gdb backtrace (decisive); `--show-goto-symex-steps` (decisive); the bisect harnesses; the 1 KiB buffer and arbitrary-`isatty` runs (decisive for the proposed decision). Wasted: the 11-minute duplicate run and one run whose filter swallowed the verdict. No build, lint or pre-push check: nothing was committed.
4. **Change that would save most:** give Kani-lane briefs a section on running one harness: a scratch project layout, `--keep-temps --verbose` to get the CBMC command line, then gdb and `--show-goto-symex-steps` on a CBMC status 139.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause, the foreign write in `out_point`, was false; the crash is a CBMC stack overflow on the stdout buffer's regrow copy.
   - `broke I13` / `rules-gap`: the *Done when* asks for a `known/` test, but `nikaia test --known` runs without Kani, so a Kani-only verdict cannot be pinned that way.
   - `knowledge: Kani | a status 139 from CBMC is a stack overflow (8 MB default); gdb on the cbmc command from --keep-temps --verbose shows the recursion.`
6. **Traps the next builder will meet:**
   - Fact: Kani | `cargo kani` on a copy of nikaia-std needs a workspace root beside it with `members` trimmed to `crates/nikaia-std` and `Cargo.lock` copied, since the crate inherits workspace dependencies.
   - Fact: Kani | `cbmc` is not on PATH; it lives at `/root/.kani/kani-0.68.0/bin/cbmc`, and `--show-goto-symex-steps` names the function where symex dies.
   - Fact: Kani | any `println` harness reaches the stdout platform calls `isatty`, `fcntl` (in `stdout_file`) and the write, none of which Kani 0.68 models, until a D4 amendment covers stdout.
7. **For the next builder in this work area (Kani):**
   - Fact: Kani | key files: `crates/nikaia-std/src/io.rs` (`OUT_SIZE`, `Buf::spill`, `by_line_decided`, `stdout_file`), `project_drive.nika` `project_drive_cargo_kani`.
   - Fact: Kani | measure command: `ulimit -v 7812500; nikaia test --kani --project P` gives one harness verdict per program.
   - Fact: Kani | 2026-12-21, d21c31c91: the `shown` harness crashes with CBMC 139 in 34 s; with an unlimited stack it fails on `isatty` after 1203 s; with `OUT_SIZE` 1024 it fails on `isatty` in 35 s.
   - Fact: Kani | 2026-12-21, d21c31c91: with `OUT_SIZE` 1024 and `is_terminal` arbitrary, the `shown` harness fails on `fcntl` in 144 s; a format-only (`format!`) harness gives SUCCESSFUL in 14 s.
