#!/bin/sh
# Every crate under crates/unsafe/ holds one `unsafe` topic and is checked on
# its own (ADR-218): its tests and lints on stable, and Miri under both of its
# aliasing models on nightly. With arguments, only those crate directories
# (CI checks each crate on its own runner, side by side).
#
# With `--kani` first, it runs Kani's bounded proofs instead (#2554), of each
# crate that has harnesses (`#[kani::proof]` under `src/`): the crates whose
# `unsafe` rests on arithmetic or a bit layout a bounded check covers whole.
# The bound of each harness is in the crate's README, *Kani's proofs*.
set -e
# Miri's nightly: the current one, as CI installs it (#2416 lifted the pin).
NIGHTLY=${NIGHTLY:-nightly}
KANI=
if [ "$1" = --kani ]; then
    KANI=1
    shift
fi
[ $# -gt 0 ] || set -- crates/unsafe/*/
if [ -n "$KANI" ]; then
    for dir in "$@"; do
        if grep -rqs 'kani::proof' "$dir/src"; then
            echo "== kani $dir"
            (cd "$dir" && cargo kani --output-format terse)
        fi
    done
    exit 0
fi
for dir in "$@"; do
    echo "== $dir"
    (
        cd "$dir"
        cargo fmt --check
        # Without features and with all of them, since a feature may carry
        # an `unsafe` of its own.
        cargo test --quiet
        cargo test --quiet --all-features
        cargo clippy --quiet --all-targets -- -D warnings
        cargo clippy --quiet --all-features --all-targets -- -D warnings
        cargo +"$NIGHTLY" miri test --quiet --all-features
        MIRIFLAGS=-Zmiri-tree-borrows cargo +"$NIGHTLY" miri test --quiet --all-features
        # A crate whose manifest names Loom has a model of its interleavings
        # (`tests/loom.rs`, behind `cfg(loom)`): every interleaving up to
        # three preemptions, so it stays in minutes (#1232). Stable is enough.
        if grep -q '^loom' Cargo.toml; then
            RUSTFLAGS="--cfg loom" LOOM_MAX_PREEMPTIONS=3 \
                cargo test --quiet --release --all-features --test loom
        fi
    )
done
