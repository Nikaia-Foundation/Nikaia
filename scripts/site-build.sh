#!/usr/bin/env bash
# Builds the documentation site into `website/_site/`. This is the build
# command Cloudflare Workers Builds runs for nikaia-lang.org (see
# `website/wrangler.jsonc`); it runs locally too.
#
# The site's source is two trees laid on top of each other: the repository's
# own Markdown where it lies (`README.md` as `/`, `docs/`, `guide/`, ...), and
# `website/`, which holds what only the site needs (the Jekyll configuration,
# the layouts and includes, the hand-written pages, the stylesheet, scripts and
# images). `website/` is laid onto the root of the copy, so `website/easy/` is
# `/easy/` on the site and `website/_config.yml` is the copy's `_config.yml`.
#
# Every step runs on a throwaway copy of the repository, never on the checkout
# itself: fencing the braces and writing the menu change files, and a local
# run must leave the working tree as it found it.
#
# Needs Ruby with Bundler, Python 3 and Node with npm.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

SITE="$ROOT/website/_site"

# The copy: everything but what is built, installed or fetched, and `website/`,
# which comes next.
tar -C "$ROOT" -cf - \
  --exclude=./.git --exclude=./target --exclude=./website --exclude=./_site \
  --exclude=./vendor --exclude=./.bundle --exclude=node_modules \
  --exclude=./.jekyll-cache --exclude=./.sass-cache \
  --exclude=./.wrangler . | tar -C "$WORK" -xf -
# ... and `website/` laid onto its root. No file in it has a namesake in the
# rest of the repository (`assets/` is shared: the badges stay beside the
# README, the stylesheet, scripts and images are in `website/assets/`).
tar -C "$ROOT/website" -cf - \
  --exclude=./_site --exclude=./.wrangler --exclude=./.jekyll-cache \
  --exclude=./.sass-cache . | tar -C "$WORK" -xf -

# The open-issue index and one page per issue. The workflow keeps their bundle
# on the branch `site-issues` (`scripts/site-issues.py`); expand it before the
# fencing below, since an issue's text may hold braces too.
python3 "$ROOT/scripts/site-issues.py" "$WORK"

# The benchmark figures against Rust, counted daily by the workflow
# `bench-history` onto the branch of that name (#3290): its chart of the last
# 30 days and its newest table take the place of the marker line in the
# performance page. The chart is `chart.html`, a block per panel that the
# page's grid wraps on a narrow screen; until the branch holds one (it is
# drawn by the tool on `main`), the single image `chart.svg` of older runs.
# Unreachable, the marker stays, an HTML comment, and the page keeps its link
# to the table of `benches/game`.
PERF="$WORK/research/performance"
HIST="https://raw.githubusercontent.com/Nikaia-Foundation/Nikaia/bench-history"
if curl -fsSL "$HIST/table.md" -o "$WORK/bench-table.md"; then
  if curl -fsSL "$HIST/chart.html" -o "$WORK/bench-chart.html" && [ -s "$WORK/bench-chart.html" ]; then
    :
  elif curl -fsSL "$HIST/chart.svg" -o "$PERF/chart.svg"; then
    echo "![Each Nikaia program's instructions divided by those of its Rust entry, day by day over the last 30 days](chart.svg)" >"$WORK/bench-chart.html"
  else
    : >"$WORK/bench-chart.html"
  fi
  awk -v chart="$WORK/bench-chart.html" -v table="$WORK/bench-table.md" '
    $0 == "<!-- bench-history -->" {
      while ((getline line < chart) > 0) print line
      print ""
      while ((getline line < table) > 0) print line
      next
    }
    { print }' "$PERF/index.md" >"$WORK/bench-index.md"
  mv "$WORK/bench-index.md" "$PERF/index.md"
  rm -f "$WORK/bench-table.md" "$WORK/bench-chart.html"
else
  echo "site-build: no bench-history figures; the page keeps its link" >&2
fi

# The pages that cite one suite each show its newest daily table of the
# same branch (#3404, #3559): the file of the suite takes the place of the
# lines between the page's markers `<!-- bench-history SUITE -->` and
# `<!-- /bench-history SUITE -->`. Unreachable or empty, the lines between
# them stay, and the page keeps its link to the README or the record the
# figures were counted in. Each entry is SUITE FILE PAGE.
for entry in \
  "yaml table-yaml.md research/libraries/index.md" \
  "solver table-solver.md research/prover/index.md" \
  "brc brc.html fast/against-tuned-rust.html"; do
  set -- $entry
  if curl -fsSL "$HIST/$2" -o "$WORK/suite-table" && [ -s "$WORK/suite-table" ]; then
    awk -v table="$WORK/suite-table" -v first="<!-- bench-history $1 -->" -v last="<!-- /bench-history $1 -->" '
      index($0, first) { print; print ""; while ((getline line < table) > 0) print line; print ""; skip = 1; next }
      index($0, last) { skip = 0 }
      !skip { print }' "$WORK/$3" >"$WORK/suite-page"
    mv "$WORK/suite-page" "$WORK/$3"
  else
    echo "site-build: no $1 table; $3 keeps its link" >&2
  fi
  rm -f "$WORK/suite-table"
done

# The home page's last section, where the project stands (#3658): the bars
# of the proved checks, the benchmarks Nikaia leads and the compiler in
# Nikaia, `progress.html` of the same branch, take the place of the lines
# between the markers `<!-- progress -->` and `<!-- /progress -->`.
# Unreachable or empty, the lines between them stay: a text that shows no
# figure, never one written by hand.
HOME_PAGE="$WORK/index.html"
if curl -fsSL "$HIST/progress.html" -o "$WORK/progress.html" && [ -s "$WORK/progress.html" ]; then
  awk -v bars="$WORK/progress.html" '
    $0 ~ /<!-- progress -->/ { print; while ((getline line < bars) > 0) print line; skip = 1; next }
    $0 ~ /<!-- \/progress -->/ { skip = 0 }
    !skip { print }' "$HOME_PAGE" >"$WORK/progress-index.html"
  mv "$WORK/progress-index.html" "$HOME_PAGE"
  rm -f "$WORK/progress.html"
else
  rm -f "$WORK/progress.html"
  echo "site-build: no progress bars; the home page keeps its text" >&2
fi

# Literal braces, fenced off from Liquid. Nikaia writes a literal brace as
# `{{`, so `{{` occurs in the specification, in decision records, the roadmap
# notes and the changelog. Jekyll hands every Markdown file to Liquid first,
# which reads `{{` as the start of a template variable: unguarded, some pages
# fail the build outright and the rest lose the text between one brace pair
# and the next, silently. Wrapping each file in `{% raw %}` tells Liquid to
# leave it alone. The marker sits inside an HTML comment, so it is invisible
# in the built page, and it goes *after* a file's opening heading, so that
# jekyll-titles-from-headings still finds that heading at the very start.
find "$WORK" -name '*.md' -print0 |
  while IFS= read -r -d '' f; do
    # The heading stays outside the fence, so a `{{` or `{%` in it (an issue
    # title can hold one) is written as an entity, which Liquid passes by.
    awk '
      NR == 1 && /^#/ { if (/\{[{%]/) gsub(/\{/, "\\&#123;"); print
                        print "<!-- {% raw %} -->"; o = 1; next }
      NR == 1         { print "<!-- {% raw %} -->"; print; o = 1; next }
                      { print }
      END             { if (o) { print ""; print "<!-- {% endraw %} -->" } }
    ' "$f" >"$f.pages" && mv "$f.pages" "$f"
  done

# The menu and the example pages.
python3 "$ROOT/scripts/site-prepare.py" "$WORK"

# Jekyll, with the gems GitHub Pages pins.
export BUNDLE_GEMFILE="$ROOT/scripts/site-jekyll/Gemfile"
export JEKYLL_ENV=production
# Sass reads the theme's stylesheets in the locale's encoding, and they are
# UTF-8; a build machine's default locale may be plain ASCII.
export RUBYOPT="${RUBYOPT:+$RUBYOPT }-Eutf-8"
bundle install --quiet

# The theme, laid into the copy as files rather than named as `theme:`. A
# theme gem's own dependencies are loaded with it, and `jekyll-theme-primer`'s
# include `jekyll-github-metadata` (`scripts/site-jekyll/Gemfile` says why that
# stays out). The repository's own files win: `website/_layouts/default.html` overrides the
# theme's layout of that name, here as on Pages.
THEME="$(bundle exec ruby -e 'print Gem.loaded_specs["jekyll-theme-primer"].full_gem_path')"
python3 - "$THEME" "$WORK" <<'PY'
import shutil, sys
from pathlib import Path
theme, work = Path(sys.argv[1]), Path(sys.argv[2])
for part in ("_includes", "_layouts", "_sass", "assets"):
    for src in (theme / part).rglob("*"):
        dst = work / src.relative_to(theme)
        if src.is_file() and not dst.exists():
            dst.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dst)
PY
# ... and the copy's `theme:` line goes, since a later config file cannot
# unset a key an earlier one set.
sed '/^theme:/d' "$WORK/_config.yml" >"$WORK/_config.yml.new"
mv "$WORK/_config.yml.new" "$WORK/_config.yml"

# Set up the way GitHub Pages sets it up: the plugins are the ones Pages turns
# on by default plus `_config.yml`'s own and the theme's, the options below are
# the ones the `github-pages` gem imposes on every Pages build (its
# `configuration.rb`),
# and `site.github` holds the fields the layout reads, which on Pages come
# from the GitHub API. The commit is the one a Workers build is running for,
# and what the stylesheet and script URLs are versioned by.
REVISION="${WORKERS_CI_COMMIT_SHA:-$(git -C "$ROOT" rev-parse HEAD 2>/dev/null || true)}"
cat >"$WORK/_config.build.yml" <<YAML
plugins_dir: $ROOT/scripts/site-jekyll/plugins
plugins:
  - jekyll-optional-front-matter
  - jekyll-readme-index
  - jekyll-relative-links
  - jekyll-titles-from-headings
  - jekyll-default-layout
  - jekyll-seo-tag
  - jekyll-sitemap
future: true
markdown: kramdown
kramdown:
  input: GFM
  hard_wrap: false
  gfm_quirks: paragraph_end
  math_engine: mathjax
  syntax_highlighter: rouge
  syntax_highlighter_opts:
    default_lang: plaintext
  template: ""
sass:
  style: compressed
github:
  build_revision: "$REVISION"
  private: false
  license:
    key: apache-2.0
  repository_url: https://github.com/Nikaia-Foundation/Nikaia
  branch: main
YAML
rm -rf "$SITE"
# From inside the copy: Jekyll 3 also reads `_layouts/` in the directory it is
# started from, and that must be the copy's.
cd "$WORK"
bundle exec jekyll build \
  --source "$WORK" --destination "$SITE" \
  --config "$WORK/_config.yml,$WORK/_config.build.yml"

# The redirects `site-prepare.py` wrote, which Cloudflare reads from the assets
# directory. Jekyll skips every file whose name starts with `_`.
cp "$WORK/_redirects" "$SITE/_redirects"

# Nikaia code blocks, highlighted from the editor grammar.
npm ci --prefix "$ROOT/scripts/site-highlight" --no-audit --no-fund
node "$ROOT/scripts/site-highlight/highlight.mjs" "$SITE"
