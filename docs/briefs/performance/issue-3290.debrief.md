1. **Most turns:** run-time refusals from the raw-sinks checks. HEAD's `game.nika` already failed because its `sh` script started with `/`. Separately, `fs::Root::Anywhere` refused an absolute cli path. The next biggest cost was syntax slips in a new tool: closure syntax, no `const`, `with` being reserved, `bool` rather than `Bool`, and a local that shadowed a function (NK1245). Each slow callgrind run (about 75 s for n-body) also added up.
2. **Looked up:**
   - the `env::current_main()`, `fs::scratch()` and `process::run(...; dir:)` test pattern;
   - that every `.md` page is wrapped in `{% raw %}` by the site build, so a Liquid include is impossible and the build has to splice the table in;
   - where the version line lives (`10-nikaia-light.md`);
   - that `website.yml` has `workflow_dispatch`.
3. **Checks:**
   - Useful: the three new tests at `--both-settings`, one real n-body `--tsv` run, one table-mode run, the workflow shell against a bare origin, the awk splice, `bash -n`, a YAML parse, pre-push per commit.
   - Partly wasted: the fails-before run of HEAD's `game.nika`. It fails anyway (prints an empty table), so it showed little. The ImageMagick attempt to render the SVG was also wasted.
4. **Biggest saver:** a line in the brief saying HEAD's `game.nika` no longer runs under the raw-sinks checks. More generally, builder-facts should list how to pass paths to `process::run` and `fs` in a script, for example `fs::Root::Dir(".")` with relative paths, and a shell script that does not start with `/`.
5. **What the issue lacked:**
   - `rules-gap`: which setting (checks off) and cpu (`x86-64-v3`) the history records, and whether the rustc version belongs in the table.
   - `broke I9`: *Done when* needs a workflow run on GitHub Actions.
   - `knowledge: Core | scripts/site-build.sh wraps every .md in {% raw %}, so generated content must be spliced in by the build, not included through Liquid.`
6. Traps:
   - `Fact: Core | Under raw-sinks warn, process::run refuses an argument starting with - or / at run time; pass a shell script as "set -e\n..." and paths relative to the working directory.`
   - `Fact: Core | fs paths from the command line under fs::Root::Anywhere are refused when absolute; open them with fs::Root::Dir(".") and relative paths.`
   - `Fact: Syntax gaps | 2.0.ln() reaches rustc as an ambiguous {float} (exit 101); log2() on a typed f64 works.`
7. Work area (CI and caches):
   - `Fact: CI and caches | .github/workflows/bench-history.yml counts benches/game daily onto the orphan branch bench-history (history.tsv, rust.tsv keyed by the Cargo.lock sha256 plus rustc --version, chart.svg, table.md) via tools/bench-history.nika append/page.`
   - `Fact: CI and caches | Measure command: NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/game/game.nika -- --tsv [--rust-from F] [CASE].`
   - `Fact: CI and caches | n-body, 2026-12-05 at a82b2520 (checks off): rust 196424537, first (v3) 325472381, speed (v3) 249475136 instructions; about 75 s.`
