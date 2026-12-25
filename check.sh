cd "$1" || exit 1; S=${2:?log dir}; mkdir -p $S; N=target/fast/nikaia
r(){ n=$1; shift; t=$SECONDS; "$@" > $S/k-$n.log 2>&1; echo "$n $? $((SECONDS-t))s"; }
RUSTUP_TOOLCHAIN=1.101.0 CARGO_TARGET_DIR=target/clip101 cargo clean -p nikaia-std -p nikaia-compiler -p nikaia >/dev/null 2>&1
( r clip101 env RUSTUP_TOOLCHAIN=1.101.0 CARGO_TARGET_DIR=target/clip101 cargo clippy --all-targets -- -D warnings
  r ledgers env NIKAIA_WORK_LOG=$PWD/target/drive-work.log $N run scripts/ledgers.nika -- --check ) &
( r unproved $N run scripts/unproved.nika -- --check
  r pages env PATH=$PWD/target/fast:$PATH $N test --project tests/page-examples
  for t in drive_ledgers_tree drive_integrate drive_relower drive_check_branch pre_push_cache_limit; do r $t $N test --project tests/compiler --filter $t; done ) &
wait; git status --short | head
