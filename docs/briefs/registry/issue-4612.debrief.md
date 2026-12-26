1. **Cost:** designing the two workflows (run order, lost events, which commit is checked), then simulating their shell steps on local repositories. That simulation took three runs, two of them because of slips in my own script.
2. **Lookups the brief could have given:** the commit SHAs of `actions/checkout` and `actions/cache`, what `check` prints and its exit codes, that `~/.cache/nikaia` holds build state worth caching, and how a tool finds its own directory (`env::current_main()`).
3. **Checks:** `registry_*`/`publish_*` at both settings (15 passed), warnings, pre-push, YAML parse, `bash -n`, the simulation. Wasted: one `--bless` that recorded a wrong first case, which I caught on reading the output. The workflows never ran on GitHub Actions.
4. **One change:** `builder.md` should say how to test a workflow locally: extract its `run:` steps and run them against local repositories with stand-ins for `gh` and `curl`.
5. **Issue lacked:**
   - `rules-gap`: how an accepted `review` reaches the job that signs; without it no new package can enter the index.
   - `rules-gap`: "*decide* runs again" needs a trigger and `actions: write`, neither of which is named.
   - `rules-gap`: a concurrency group keeps only the newest waiting run, so a run cannot look at its own check alone.
   - `knowledge: Core | The registry tests copy tools/registry file by file, so a new source file there must be added to each test's list.`
6. **Traps:**
   - `Fact: Core | fs::exists(".", root) throws "the name leaves the root it was given"; ask for the directory by name from its parent root.`
   - `Fact: Core | --bless records a wrong output without complaint and does not show stderr, so read the .stdout after it and print a failed command's refusal to stdout.`
7. **Same work area:**
   - `Fact: Registry | Key files: tools/registry/src/{main,index,publish,check,workflows}.nika, tools/registry/workflows/, ADR-registry-1 D3 and D5.`
   - `Fact: Registry | Tests: nikaia test --both-settings --project tests/compiler --filter registry_ --filter publish_, 15 passed, over 2 minutes, so run it in the background (2026-12-26, 0e0e2315).`
   - `Fact: Registry | Both workflows pin toolchain commit 71fb1450, which must reach the public repository with that SHA; a change to check.nika takes effect there only when TOOLCHAIN is raised in both files (2026-12-26, 0e0e2315).`
