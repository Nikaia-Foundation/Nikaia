#!/bin/sh
# The tests of the crate winnow-grammar, each `grammar! { }` in them replaced
# by the Rust the generator in Nikaia writes for it, built and run over the
# runtime in Nikaia (`runtime/`): the proof that what the generator writes
# parses as the crate's macro does.
#
#     packages/parser-generator/transplant.sh WINNOW_GRAMMAR [NIKAIA]
#
# WINNOW_GRAMMAR: a checkout of keywan-ghadami/winnow-grammar; NIKAIA: the
# compiler, default `nikaia`.
#
# The project is written to target/transplant here; `cargo test` runs there,
# its output in target/transplant/test.log. The Rust around a grammar stays
# as the crate has it. The names it writes of `winnow` and `winnow_grammar`
# are two small crates over the runtime (`transplant/winnow`,
# `transplant/winnow_grammar`), and what neither can answer is rewritten by
# name (`transplant/before.sed`, on the crate's file; `transplant/after.sed`,
# on the generator's; `transplant/by_test/NAME.sed`, what only one test needs).
#
# Left out by name:
#   ui_tests.rs          the macro's refusals, which `compare.sh` checks
#   spare_kept_test.rs   inside of the crate's runtime; the same is tested in
#   ascii_scan_test.rs   runtime/context.nika and runtime/ascii.nika
#   stream_held_test.rs  the held parse, which waits for its buffers (#5901)
# and a grammar in a `macro_rules!` (`grammar $name`), which is no grammar yet.
#
# The project is built in edition 2024, which the tokens the generator writes
# are written for: its `impl FnMut` results capture the lifetimes in scope.
set -e
[ -d "$1/winnow-grammar-macros" ] || { echo "usage: transplant.sh WINNOW_GRAMMAR [NIKAIA]: a checkout of winnow-grammar" >&2; exit 2; }
root=$(cd "$1" && pwd)
nk=${2:-nikaia}
here=$(cd "$(dirname "$0")" && pwd)
std=$(cd "$here/../../crates/nikaia-std" && pwd)
out="$here/target/transplant"
rm -rf "$out"
mkdir -p "$out/crate" "$out/src" "$out/tests"
(cd "$root" && git archive HEAD tests) | tar -x -C "$out/crate"
cp -r "$here/transplant/winnow" "$here/transplant/winnow_grammar" "$out"
sed "s|@STD@|$std|" "$here/transplant/Cargo.toml" > "$out/Cargo.toml"
sed -i "s|\"../nikaia-std\"|\"$std\"|" "$out/winnow/Cargo.toml" "$out/winnow_grammar/Cargo.toml"
: > "$out/src/lib.rs"
for f in "$out"/crate/tests/*.rs; do
	name=$(basename "$f")
	case $name in ui_tests.rs|spare_kept_test.rs|ascii_scan_test.rs|stream_held_test.rs) continue ;; esac
	grep -q 'grammar \$' "$f" && continue
	sed -E -i -f "$here/transplant/before.sed" "$f"
	if [ -f "$here/transplant/by_test/${name%.rs}.sed" ]; then
		sed -E -i -f "$here/transplant/by_test/${name%.rs}.sed" "$f"
	fi
	(cd "$here/cli" && "$nk" run -- transplant "$f") > "$f.new"
	sed -E -f "$here/transplant/after.sed" "$f.new" > "$out/tests/$name"
done
rm -rf "$out/crate"
cd "$out"
cargo test --no-fail-fast > test.log 2>&1 || true
grep -E "^test result:|FAILED|^error" test.log | sort | uniq -c
