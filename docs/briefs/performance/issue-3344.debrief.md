1. **Most time:** getting a local winnow-grammar into a Nikaia build. A project's `.cargo/config.toml` patch was silently ignored. The first patched count matched the base, and a cached project `target/` hid the wrapper. Second came the disk filling up (781 MB free) mid-build, and a `compare-perf.sh` run that died with only `exit 1`.
2. **Looked up:** how `nikaia build` calls cargo (cwd `~/.cache/nikaia/tools`, a shared rlib `--target-dir`). Also that winnow-grammar was not pushable from here, and that the pin had moved from 43857535 to 2909ed06 on a side branch.
3. **Checks:** winnow-grammar `cargo test --workspace` twice, `compare-perf` on `cut_profile` twice, and seven 1brc callgrind builds. Wasted: the `.cargo/config.toml` build, the build cached in the project `target/`, the first full `compare-perf` (disk) and the annotate attempts. A short Python reader of the callgrind file did the job.
4. **One change:** the brief should say up front whether the builder can push to an external repository, and how to build Nikaia against a local checkout of a dependency (the cargo `--config` patch wrapper).
5. **What the issue lacked:**
   - `broke I9`: items 2 and 3 need push access to winnow-grammar, which a builder lacks.
   - `wrong I7`: the issue counts about 9 instructions a row, but 2 of them are `cut_begin`'s depth load and spill, which stay. After the end-of-scope change a load, compare, branch, layout jump and a reload remain, so the realistic gain is about 2.6, under the 4 asked.
   - `rules-gap`: the order's all-cold form was never checked against item 2's own criterion. It fails it: the `*_cut` cases get 0.6–0.9 % slower in both builds.
   - `knowledge: Measuring | to count a Nikaia program against a local crate, a PATH cargo wrapper adds --config patch and a private --target-dir`.
6. **Traps:**
   - Fact: Measuring | `nikaia build` runs cargo from `~/.cache/nikaia/tools` with a shared rlib target dir, so a project's `.cargo/config.toml` `[patch]` is ignored; use a PATH `cargo` wrapper adding `--config 'patch."URL".CRATE.path="..."'` and its own `--target-dir`, and delete the project `target/` first.
   - Fact: Core | a winnow-grammar `cargo test --workspace` leaves about 4 GB in its `target/`, and `/` had under 1 GB free: delete it right after.
7. **For the next builder here:**
   - Fact: Grammar | 2026-12-06, develop 497b84641, winnow-grammar 2909ed06: 1brc.nika at 16 units, 1M rows, user-pool = 1, counts 199.89 Ir a row optimized and 202.87 safe; the inline single-None `cut_end` gives 197.27 and 200.25 (patch: `docs/briefs/performance/issue-3344.winnow-grammar.patch`).
   - Fact: Grammar | `compare-perf.sh` restricted to `cut_profile` (copy the script with the other profile rows deleted, run with `TMPDIR` under the scratchpad) takes about 10 minutes and needs about 2 GB free.
