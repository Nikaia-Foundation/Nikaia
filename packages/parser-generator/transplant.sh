#!/bin/sh
# The crate's tests, benches and examples, each `grammar! { }` in them
# replaced by the Rust Nikaia's port generates for it, built and run: the
# proof beside the oracle's token comparison that the port writes what the
# macro writes.
#
#     packages/parser-generator/transplant.sh WINNOW_GRAMMAR [NIKAIA]
#
# WINNOW_GRAMMAR: a checkout of keywan-ghadami/winnow-grammar; NIKAIA: the
# compiler, default `nikaia`.
#
# A copy of the crate's committed tree goes to target/transplant here;
# `cargo test` runs there, its output in target/transplant/test.log.
# `tests/ui` stays as it is: those files check the macro's refusals, which
# the oracle compares (`check`).
#
# The copy is built in edition 2024: the macro crate's edition, which the
# tokens it writes carry (`Span::mixed_site()`), so its `impl Parser` results
# capture the lifetimes in scope as there. Written into a file of the 2021
# crate, the same tokens would capture none (`ref_param_test`: E0700).
set -e
[ -d "$1/winnow-grammar-macros" ] || { echo "usage: transplant.sh WINNOW_GRAMMAR [NIKAIA]: a checkout of winnow-grammar" >&2; exit 2; }
root=$(cd "$1" && pwd)
nk=${2:-nikaia}
here=$(cd "$(dirname "$0")" && pwd)
out="$here/target/transplant"
rm -rf "$out"
mkdir -p "$out"
(cd "$root" && git archive HEAD) | tar -x -C "$out" --exclude=nikaia
sed -i 's/^edition = "2021"$/edition = "2024"/' "$out/Cargo.toml"
for f in "$out"/tests/*.rs "$out"/benches/*.rs "$out"/benches/shared/*.rs "$out"/examples/*.rs; do
	# A grammar in a `macro_rules!` (`grammar $name`) is no grammar yet: such
	# a file keeps the macro.
	grep -q 'grammar \$' "$f" && continue
	(cd "$here/cli" && "$nk" run -- transplant "$f") > "$f.new"
	mv "$f.new" "$f"
done
cd "$out"
cargo test --no-fail-fast --features rayon > test.log 2>&1 || true
grep -E "^test result:|FAILED|^error" test.log | sort | uniq -c
