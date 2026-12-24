1. **Cost:** two cold builds, 11m10s for a62cc7f334's binary and 10m58s for HEAD's. The second was my own fault: my script ran `rm -rf target` in the shared checkout. The simplex callgrind runs did not finish at all.
2. **Looked up:** who calls `bounds::proven_run`, and that `proven_taken` hands the kept proof on. The brief could have said that `proven_for_lowering` is that shared proof.
3. **Checks:** `pre-push.nika` twice (once was enough, I reworded a sentence after the first) and the commit dry run. No tests, clippy or build check of the change, as it is documentation only. The native, counter and work-log runs gave verdicts and context, but the work log's repeated lines stayed unexplained.
4. **One change:** a measuring order should state the command's current native time and a stop threshold. Simplex takes 134 s wall now against 35 s on 087fddda1, so its callgrind run should have been planned as a detached job from the start.
5. **Issue lacked** (judged from the rules quoted in builder.md; I did not open `docs/issues.md` for this answer):
   - `rules-gap`: no current run time for the simplex command, so nobody saw that it does not fit a 150-minute run.
   - `rules-gap`: it did not say which tree each binary measures; I used each commit's own, so the inputs differ.
   - `knowledge: Ledger and bounds proofs | proven_for_lowering runs inside panics::infer and proven_taken hands its proof to the lowering, so its Ir is not a walk only the lowering needs (seen for drive.nika, not yet counted for packages/logic).`
6. **Traps:**
   - Fact: Core | A measuring script that removes `target/` must refuse any directory outside its scratch copy: the shared `target/` also holds `bins/` and the driver's `ledger-tree` worktree.
   - Fact: Core | Hardware instruction counters are not available in this container (`perf_event_open` failed, 2026-12-23), so callgrind is the way to an exact count.
7. **Next builder:**
   - Fact: Ledger and bounds proofs | `check --bounds scripts/drive.nika`, cold under callgrind: 33.33 G Ir on 702aaa236e against 37.75 G on a62cc7f334, about 5.5 minutes per run with four in parallel (2026-12-23).
   - Fact: Ledger and bounds proofs | `check --bounds src/sv_simplex.nika` in a copy of `packages/logic`, cold and native: 134 s wall, 421.0 s user on 702aaa236e (2026-12-23); callgrind did about 0.13 G Ir per second, so plan hours.
   - Fact: Ledger and bounds proofs | The #4044 simplex counts were still running when the run ended (2026-12-23): check `/tmp/claude-0/issue-4044/cg.log` for `exit 0`, then run `ann.sh before_simplex after_simplex` there, and remove `/home/user/nk-before` afterwards.
