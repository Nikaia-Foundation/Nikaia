#!/bin/sh
# Which of CI's slower jobs a change needs, written to $GITHUB_OUTPUT.
#
# * `unsafe` - the crates under crates/unsafe/ are their own workspaces and
#   nothing outside them is in their build, so their tests, clippy and Miri say
#   something new only when one of them, or the script that checks them,
#   changed.
# * `floor` - the whole suite on the oldest Rust Nikaia claims (ADR-305). Any
#   change can reach for an API newer than the floor, so it runs on every push
#   to develop or main and on the weekly schedule; on a pull request only where
#   the change is to a manifest, the lock file, the toolchain or the floor
#   itself - the places a floor is declared.
# * `arm64` - the whole suite on a 64-bit ARM machine. Nothing in the tree
#   names that architecture, so what it can break is what differs between
#   machines underneath: the runtime and its `unsafe` crates (atomics, memory
#   ordering, io_uring, mmap), and the dependencies. It runs weekly, and on
#   any push or pull request only where one of those changed (owner,
#   2026-11-14: a run in minutes; the job took 57 of them on every push); on
#   `stage` also where the compiler changed, whose generated Rust can differ
#   there (owner, 2026-12-19).
#
# * `docs` - the change touches only documentation: Markdown outside
#   docs/specification/, CHANGELOG.md and the code trees (crates/, packages/,
#   examples/, benches/, tools/, scripts/, tests/), guide/, and the website's
#   own files. Then every build and test job is off (nothing there can break
#   them); the `changes` job runs the cheap checks itself. On a push to develop
#   the comparison is with `git merge-base origin/main HEAD`, so every change
#   since the last tested commit counts (#861); pull requests and main use $BASE.
# * `examples` - with `docs`: a `nika` example of website/ or guide/ changed
#   (a ```nika fence, or a `<code class="language-nika">`), so the examples
#   job builds the compiler and compares every example with
#   tests/page-examples/EXPECTED.txt. A change to the prose around them needs no
#   compiler. Without `docs` the examples run in a `test` shard.
# * `docs` too for a change of helper scripts only (owner, 2026-11-19, #2347):
#   every path is documentation or a `scripts/X.nika` that no workflow runs
#   (a `scripts/X.nika` on a line of .github/workflows/*.yml outside a
#   comment, on a line whose failure `|| true` does not ignore), that is not pre-push.nika and that has a test named after it
#   (tests/compiler/tests/*.nika holding X, `-` as `_`, or its first `_`
#   word of five letters or more: drive_named_filters in scripts/drive.nika,
#   which ran those tests before the push). tools/, tests, this script and
#   the workflows stay code. The rule is drive_scripts_only's.
#
# Everything is on for a manual run, a scheduled one, a first push of a branch
# (but a `ci/` branch: it is compared with main like develop)
# (nothing to compare against), and when the workflow itself changed.
set -e
out=${GITHUB_OUTPUT:-/dev/stdout}
all() {
    echo "unsafe=true" >>"$out"
    echo "floor=true" >>"$out"
    echo "arm64=true" >>"$out"
    echo "docs=false" >>"$out"
    echo "examples=false" >>"$out"
    exit 0
}
# The `nika` examples of a page, fences and HTML code elements alike, one
# block after another, each closed by a line `--`.
examples_of() {
    awk '
        /^[ \t]*```nika[ \t]*$/ { fence = 1; next }
        fence && /^[ \t]*```[ \t]*$/ { fence = 0; print "--"; next }
        fence { print; next }
        {
            line = $0
            while (1) {
                if (!tag) {
                    i = index(line, "<code class=\"language-nika\">")
                    if (!i) break
                    line = substr(line, i + 28)
                    tag = 1
                }
                j = index(line, "</code>")
                if (!j) { print line; break }
                print substr(line, 1, j - 1)
                print "--"
                line = substr(line, j + 7)
                tag = 0
            }
        }'
}
case "$EVENT" in
workflow_dispatch | schedule) all ;;
esac
# A push to develop is compared with what main already holds (the last tested
# commit), not with the previous push: a docs-only push on top of an untested
# code commit must run everything, or `promote` would move main onto it.
# A driver's `ci/<lane>` branch (nikaia.yml) is the commit it would push to
# develop, compared the same way.
trunk=false
if [ "$EVENT" = "push" ]; then
    case "$REF" in refs/heads/develop | refs/heads/ci/*) trunk=true ;; esac
fi
if [ "$trunk" = true ]; then
    if mb=$(git merge-base origin/main HEAD 2>/dev/null) && [ -n "$mb" ]; then
        BASE=$mb
    fi
fi
case "$BASE" in
"" | 0000000000000000000000000000000000000000) all ;;
esac
changed=$(git diff --name-only "$BASE" HEAD) || all
echo "changed since $BASE:"
echo "$changed" | sed 's/^/  /'
if echo "$changed" | grep -q '^\.github/workflows/\|^scripts/ci-changes\.sh$'; then
    all
fi
code=$(echo "$changed" | grep -v -E '^(guide|website)/' |
    grep -v -E '^(CHANGELOG\.md|(crates|packages|examples|benches|tools|scripts|tests|docs/specification)/.*)$' |
    grep -v -E '\.md$' || true)
code2=$(echo "$changed" | grep -E '^(CHANGELOG\.md|(crates|packages|examples|benches|tools|scripts|tests|docs/specification)/)' || true)
# The paths that are not documentation by the rule above.
nondocs=$( { echo "$changed" | grep -v -E '^(guide|website)/' | grep -v -E '\.md$'
    echo "$changed" | grep -E '^(CHANGELOG\.md|(crates|packages|examples|benches|tools|scripts|tests|docs/specification)/)'; } |
    grep -v '^$' | sort -u || true)
# The scripts a workflow runs, one name a line.
run_by_workflow=$(cat .github/workflows/*.yml 2>/dev/null | grep -v '^[[:space:]]*#' |
    sed 's/ #.*//' | grep -v -F '|| true' | grep -o 'scripts/[A-Za-z0-9_-]*\.nika' | sed 's|^scripts/||; s|\.nika$||' | sort -u || true)
# True when a test in tests/compiler/tests is named after script X.
named_test() {
    key=$(echo "$1" | tr - _)
    first=${key%%_*}
    tests=$(ls tests/compiler/tests 2>/dev/null | grep '\.nika$' || true)
    echo "$tests" | grep -q -F "$key" && return 0
    [ "$first" != "$key" ] && [ ${#first} -ge 5 ] && echo "$tests" | grep -q -F "$first" && return 0
    return 1
}
scripts_only=true
[ -n "$nondocs" ] || scripts_only=false
for f in $nondocs; do
    x=$(echo "$f" | sed -n 's|^scripts/\([^/]*\)\.nika$|\1|p')
    if [ -z "$x" ] || [ "$x" = pre-push ] || echo "$run_by_workflow" | grep -q -x -F "$x" || ! named_test "$x"; then
        scripts_only=false
        break
    fi
done
if [ -z "$code" ] && [ -z "$code2" ] && [ -n "$changed" ]; then
    echo "documentation only: build and test jobs are skipped"
elif [ "$scripts_only" = true ]; then
    echo "helper scripts with named tests and documentation only: build and test jobs are skipped"
fi
if [ "$scripts_only" = true ] || { [ -z "$code" ] && [ -z "$code2" ] && [ -n "$changed" ]; }; then
    for k in unsafe floor arm64; do echo "$k=false" >>"$out"; done
    echo "docs=true" >>"$out"
    examples=false
    for f in $(echo "$changed" | grep -E '^(guide|website)/.*\.(md|html)$' || true); do
        before=$(git show "$BASE:$f" 2>/dev/null | examples_of || true)
        after=$( [ -f "$f" ] && examples_of <"$f" || true)
        if [ "$before" != "$after" ]; then
            echo "an example changed in $f: the examples job runs"
            examples=true
        fi
    done
    echo "examples=$examples" >>"$out"
    exit 0
fi
echo "docs=false" >>"$out"
echo "examples=false" >>"$out"
if echo "$changed" | grep -q '^crates/unsafe/\|^scripts/check-unsafe-crates\.sh$'; then
    echo "unsafe=true" >>"$out"
else
    echo "unsafe=false" >>"$out"
fi
if [ "$trunk" = true ] || { [ "$EVENT" = "push" ] && [ "$REF" = "refs/heads/main" ]; }; then
    echo "floor=true" >>"$out"
elif echo "$changed" | grep -q 'Cargo\.toml$\|^Cargo\.lock$\|^rust-toolchain\.toml$\|^scripts/check-floor\.sh$'; then
    echo "floor=true" >>"$out"
elif git diff "$BASE" HEAD -- crates/nikaia/src/emit/mod.rs | grep -q '^[+-]pub const RUST_FLOOR'; then
    echo "floor=true" >>"$out"
else
    echo "floor=false" >>"$out"
fi
# On `stage` (`stage.yml`) the compiler counts too (owner, 2026-12-19): the
# Rust its code generation writes can differ on ARM (atomics, layout,
# `unsafe`), and there the tests hold up nobody. Elsewhere it does not start
# the job.
arm_paths='^crates/nikaia-std/\|^crates/unsafe/\|^packages/parser-generator/runtime/\|Cargo\.toml$\|^Cargo\.lock$\|^rust-toolchain\.toml$'
if [ "$REF" = "refs/heads/stage" ]; then
    arm_paths="$arm_paths"'\|^crates/nikaia/\|^crates/nikaia-compiler/'
fi
if echo "$changed" | grep -q "$arm_paths"; then
    echo "arm64=true" >>"$out"
else
    echo "arm64=false" >>"$out"
fi
