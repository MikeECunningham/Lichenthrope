#!/usr/bin/env bash
# Run on a Linux host with the Rust musl ARM64 target and qemu-aarch64.
set -euo pipefail
cd "$(dirname "$0")/.."
root=${CARGO_TARGET_DIR:-target}
emulator=${QEMU_AARCH64:-qemu-aarch64}
command -v "$emulator" >/dev/null || {
    echo "Set QEMU_AARCH64 to your qemu-aarch64 binary." >&2
    exit 2
}
cargo build -p lichenthrope --locked --release --bin lichenthrope
target=aarch64-unknown-linux-musl
# Use BLAKE3's pure Rust implementation on ARM so no external cross-compiler
# is needed. The host executable uses its own normal optimized hash backend.
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER=rust-lld \
    cargo build -p lichenthrope --locked --release --target "$target" --bin lichenthrope --features blake3/pure
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
native="$root/release/lichenthrope"
arm=("$emulator" "$root/$target/release/lichenthrope")
compare() {
    local mode=$1
    shift
    local args=(--mode "$mode" --map examples/courtyard.variant.json "$@")
    RAYON_NUM_THREADS=1 "$native" record "$tmp/host.ltln" "${args[@]}"
    RAYON_NUM_THREADS=3 "${arm[@]}" record "$tmp/arm.ltln" "${args[@]}"
    cmp "$tmp/host.ltln" "$tmp/arm.ltln"
    RAYON_NUM_THREADS=3 "${arm[@]}" verify "$tmp/host.ltln"
    "$native" verify "$tmp/arm.ltln"
}
compare Ctf --inputs examples/courtyard.inputs.json --seed 7 --ticks 7200
compare Survival --rules examples/boosts.json --seed 311 --inputs examples/run.json --ticks 1975
compare Hill --rules examples/roaming-hill.json --seed 19 --ticks 1800 --bots
echo "Cross-architecture timeline checks passed."
