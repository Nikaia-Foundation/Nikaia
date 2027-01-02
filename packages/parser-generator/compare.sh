#!/bin/sh
# Every `grammar! { }` of the crate's tests, ui tests, benches and examples,
# read and checked by the port and by the crate: which grammars each refuses
# and in which words, compared line by line. What a grammar the port accepts
# is worth when it runs, `transplant.sh` shows.
#
#     packages/parser-generator/compare.sh WINNOW_GRAMMAR [NIKAIA]
#
# WINNOW_GRAMMAR: a checkout of keywan-ghadami/winnow-grammar, whose reader is
# the reference and whose files hold the grammars; NIKAIA: the compiler,
# default `nikaia`.
#
# Writes target/compare/check.log here; prints the counts and every file that
# differs.
[ -d "$1/winnow-grammar-macros" ] || { echo "usage: compare.sh WINNOW_GRAMMAR [NIKAIA]: a checkout of winnow-grammar" >&2; exit 2; }
root=$(cd "$1" && pwd)
nk=${2:-nikaia}
here=$(cd "$(dirname "$0")" && pwd)
ln -sfn "$root" "$here/oracle/crate"
oracle="$here/oracle/target/release/oracle"
out="$here/target/compare"
mkdir -p "$out"
: > "$out/check.log"
(cd "$here/oracle" && cargo build -q --release) || exit 1
cd "$here/cli"
for f in "$root"/tests/*.rs "$root"/tests/ui/*.rs "$root"/benches/*.rs "$root"/benches/shared/*.rs "$root"/examples/*.rs; do
	grep -q 'grammar!' "$f" || continue
	"$oracle" check "$f" > "$out/theirs.txt"
	"$nk" run -- check "$f" > "$out/ours.txt" 2> "$out/ours-err.txt"
	if cmp -s "$out/ours.txt" "$out/theirs.txt"; then
		echo "$f: same" >> "$out/check.log"
	else
		echo "$f: differs" >> "$out/check.log"
		diff "$out/theirs.txt" "$out/ours.txt" | head -6 >> "$out/check.log"
	fi
done
git -C "$here" checkout -- nikaia.contracts nikaia.derived nikaia.lock nikaia.proofs cli/nikaia.contracts cli/nikaia.derived cli/nikaia.lock cli/nikaia.proofs 2>/dev/null
echo "check: $(grep -c ': same' "$out/check.log") files same, $(grep -c ': differs' "$out/check.log") differ"
grep -A6 ': differs' "$out/check.log" | head -40
