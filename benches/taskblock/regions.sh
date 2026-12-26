#!/usr/bin/env bash
# Option F against `global`, `block` and `pages` (#1457, ADR-327 D5/D10):
# a bump region per loop turn over pages. Instructions and mispredicted
# branches per request (callgrind, a run of no request subtracted), and the
# peak of bytes held (a build with the `peak` feature), on every workload of
# `src/workload.rs`. The tree turn also prints instructions per node.
#
#   benches/taskblock/regions.sh             20 000 requests, 70 trees
#   benches/taskblock/regions.sh 5000 14     quicker
set -euo pipefail

root=$(cd "$(dirname "$0")/../.." && pwd)
requests=${1:-20000}
trees=${2:-70}
work=${TMPDIR:-/tmp}/taskblock-regions
mkdir -p "$work"
command -v valgrind >/dev/null || { echo "regions.sh needs valgrind (callgrind)"; exit 1; }
bin="$root/target/release"
programs="global block pages regions"
workloads="http|long http|long keep10|long keep50|spill|long spill|tree|long tree"

# The peaks first, from a build that counts them.
cargo build --manifest-path "$root/Cargo.toml" --release --quiet -p taskblock-bench --features peak
declare -A peak
IFS='|'
for w in $workloads; do
    IFS=' '
    n=$requests
    [[ $w == *tree ]] && n=$trees
    for p in $programs; do
        [[ $p == block && $w == long* ]] && continue
        peak["$p|$w"]=$("$bin/$p" "$n" $w 2>&1 >/dev/null | awk '/^peak/ { print $2 }')
    done
    IFS='|'
done
IFS=' '

cargo build --manifest-path "$root/Cargo.toml" --release --quiet -p taskblock-bench

count() {
    local out="$work/cg.$1.$2.${3// /_}"
    valgrind --tool=callgrind --branch-sim=yes --callgrind-out-file="$out" \
        "$bin/$1" "$2" $3 > /dev/null 2>&1
    awk '/^summary/ { print $2, $4 + $6 }' "$out"
}

echo "| workload | allocator | instructions / request | mispredicted / request | peak bytes held | instructions / node |"
echo "|---|---|---:|---:|---:|---:|"
IFS='|'
for w in $workloads; do
    IFS=' '
    n=$requests
    [[ $w == *tree ]] && n=$trees
    # The same output first, byte for byte, or the counts mean nothing.
    ref=$("$bin/global" "$n" $w)
    nodes=$(echo "$ref" | awk '/nodes/ { print $3 }')
    for p in $programs; do
        [[ $p == block && $w == long* ]] && continue
        [[ $("$bin/$p" "$n" $w) == "$ref" ]] || { echo "$p prints something else on $w"; exit 1; }
        read -r ir0 mis0 < <(count "$p" 0 "$w")
        read -r ir mis < <(count "$p" "$n" "$w")
        awk -v w="$w" -v p="$p" -v t="$n" -v ir="$ir" -v ir0="$ir0" -v m="$mis" -v m0="$mis0" \
            -v peak="${peak["$p|$w"]}" -v nodes="${nodes:-0}" \
            'BEGIN {
                node = nodes > 0 ? sprintf("%.1f", (ir - ir0) / nodes) : ""
                printf "| %s | `%s` | %.0f | %.1f | %s | %s |\n", w, p, (ir - ir0) / t, (m - m0) / t, peak, node
            }'
    done
    IFS='|'
done
