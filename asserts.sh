cd "$1" || exit 1; S=${2:?log dir}; f=0; n=0
for a in $(find tests/compiler/tests -name '*.asserts' | sort); do t=$(basename $a .asserts); n=$((n+1))
 target/fast/nikaia test --project tests/compiler --filter $t > $S/as.log 2>&1 || { f=$((f+1)); echo "RED $t"; cp $S/as.log $S/as-$t.log; }
done; echo "asserts $n red $f"
