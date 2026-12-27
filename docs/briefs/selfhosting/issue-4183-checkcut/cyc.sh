cd /home/user/Nikaia; export NIKAIA_CACHE_LIMIT=2G
F=$(git status --short | grep '\.nika$' | awk '$1!="D"{print $2}')
for f in $F; do target/fast/nikaia fmt $f 2>&1 | grep -v '^formatted'; done
target/fast/nikaia lower-std 2>&1 | grep -E '^ *(error|Error)|-->|files from' | head -30
cargo build --profile fast -p nikaia --message-format short 2>&1 | grep -E ' error' | head -20
target/fast/nikaia lower-std 2>&1 | grep -E 'files from|already|^ *(error|Error)'
git status --short crates/*/src/lowered crates/*/src/lowered.rs
echo CYC-DONE
