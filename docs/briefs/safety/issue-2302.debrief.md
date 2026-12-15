Three commits landed locally: the D15 lines for inventory and the rod (3c4f0b2e), `project_drive.nika` from 28 NK1308 sites to 11 (d621b0a9), and `project_tests.nika` from 35 to 0 (06001c01); the report is written. Eight compiler files, `scripts/` and the yaml package tests are still open.

Two flaws in my report: the second Found line (the `Root::join` hole) gives a retyped snippet, not the probe copied whole, so the bug lane must re-run it. I also wrote the `Pushed:` line by hand with all three shas; the commit script normally writes it.

1. **Most cost:** listing NK1308 sites (`lower-std` shows none; `nikaia check FILE` takes about 7 minutes per file) and four build cycles of about 10 minutes each. One cycle was wasted because I changed a shared helper's signature without first grepping its callers in other files.
2. **Looked up that the brief could have handed me:**
   - ADR-raw-sinks-1 D11–D16.
   - The prover's rule that only `Root` forms and guarded joins are proved (`prover_walk.nika` ~2740).
   - That a `Dir` root must exist before use, and that `fs::copy` takes one root.
   - That `project_check_raw_sinks_in_std` passes `allow=[]`.
   - That a manifest in `scripts/` breaks `nikaia run`.
   - The `--filter` flag of `nikaia test`.
3. **Checks:**
   - Useful: the cycle, `nikaia check` per file, the splice and rustc test programs (both settings), the output tests of `examples/report`, the inventory build, pre-push.
   - Wasted: `test --std --filter project_drive`, which matched 0 tests, and the cycle that hit the callers' NK1101.
4. **One change:** give the brief a per-file list of NK1308 sites from a reference `check`, plus the rule "grep every caller before changing a compiler helper's signature".
5. **What the issue lacked:**
   - `wrong I3`: it assumes a `nikaia.toml` for `nikaia` and manifests for single-file scripts; neither can exist.
   - `wrong I4`: the site count for `scripts/` is about 210, not 52.
   - `broke I6`: where `nikaia`'s own D15 line lives is a decision not taken yet, and the issue was filed `ready`.
   - `knowledge: Core | NK1308 shows only under nikaia check FILE, never in lower-std output.`
6. **Traps for the next builder:**
   - `Fact: Core | a fs::Root::Dir on a directory that does not exist refuses every name, so create the directory first.`
   - `Fact: Lowering | a compiler helper's callers in other .nika files show up only as NK1101 in lower-std, so grep them before changing a signature.`
   - `Fact: Core | fs::copy takes one root, so copying across two Dir roots is fs::read plus fs::write, which drops mode bits.`
   - `Fact: Core | running the rust-library-splice test programs adds about 0.8 GB of cache per entry, so remove your own entries at the end.`
