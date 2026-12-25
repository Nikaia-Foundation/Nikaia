cd "$1" || exit 1; S=${2:?log dir}; mkdir -p $S
b(){ cargo build --profile fast -p nikaia > $S/p-build.log 2>&1 || { echo "build FAILED"; tail -20 $S/p-build.log; exit 1; }; }
dig(){ find crates/nikaia-compiler/src/lowered* -type f | sort | xargs md5sum | md5sum; }
b; echo "built $(date -u +%T)"
for i in 1 2 3 4 5; do
  x=$(dig); target/fast/nikaia lower-std > $S/p-lower$i.log 2>&1 || { echo "lower-std FAILED"; tail -20 $S/p-lower$i.log; exit 1; }
  y=$(dig); echo "lower-std pass $i $( [ "$x" = "$y" ] && echo fixed || echo changed) $(date -u +%T)"
  [ "$x" = "$y" ] && break; b
done
[ "$x" = "$y" ] || { echo "no fixed point"; exit 1; }
rm -f target/h-work.log; NIKAIA_WORK_LOG=$PWD/target/h-work.log target/fast/nikaia run scripts/ledgers.nika -- --refresh > $S/p-ledgers.log 2>&1; echo "ledgers refresh $? $(date -u +%T)"
cargo run --profile fast -p nikaia --example specification > $S/EXPECTED.pnew 2> $S/p-spec.err && cp $S/EXPECTED.pnew tests/specification/EXPECTED.txt; echo "specification $?"
git status --short | grep -v '^[AM]  ' | head -40
wc -l target/h-work.log; target/fast/nikaia run scripts/workgate.nika -- --log target/h-work.log 2>&1 | tail -30; echo "workgate rc ${PIPESTATUS[0]}"
git add -A crates packages tests
target/fast/nikaia run scripts/pre-push.nika > $S/p-pp.log 2>&1; echo "pre-push rc $? $(date -u +%T)"; grep -E " red|^error" $S/p-pp.log | cut -c1-200
