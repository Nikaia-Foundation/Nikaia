#!/bin/sh
# Every crate under crates/unsafe/ holds one `unsafe` topic and is checked on
# its own (ADR-218): its tests and lints on stable, and Miri under both of its
# aliasing models on nightly. With arguments, only those crate directories
# (CI checks each crate on its own runner, side by side).
set -e
# Miri's nightly: the current one, as CI installs it (#2416 lifted the pin).
NIGHTLY=${NIGHTLY:-nightly}
[ $# -gt 0 ] || set -- crates/unsafe/*/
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
