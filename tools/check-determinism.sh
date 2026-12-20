#!/usr/bin/env bash
# Run from any directory. No changes to the Steam installation.
set -eu -o pipefail
cd "$(dirname "$0")/.."
export OVERGROWTH_DATA=${OVERGROWTH_DATA:-"$HOME/.local/share/Steam/steamapps/common/Overgrowth/Data"}
if [[ ! -f "$OVERGROWTH_DATA/Characters/turner.xml" ]]; then
    echo "Set OVERGROWTH_DATA to the installed Data directory." >&2
    exit 2
fi
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
cargo test -p lichenthrope --locked --features client -- --include-ignored
root=${CARGO_TARGET_DIR:-target}
# Capture the executables once. Later Cargo jobs may relink target/debug
# while a long cross-build check is running.
cargo build -p lichenthrope --locked --bin lichenthrope
cp "$root/debug/lichenthrope" "$tmp/debug"
cargo build -p lichenthrope --locked --release --bin lichenthrope
cp "$root/release/lichenthrope" "$tmp/release"
ticks=${LICHENTHROPE_CHECK_TICKS:-3600}
for mode in Campaign Arena Survival Sandbox Deathmatch Ctf Blade Hill Juggernaut Infection Vip Territories Assault; do
    file="$tmp/$mode.ltln"
    RAYON_NUM_THREADS=1 "$tmp/debug" record "$file" --mode "$mode" --ticks "$ticks" --bots
    RAYON_NUM_THREADS=4 "$tmp/release" verify "$file"
done
args=(--mode Survival --map examples/courtyard.variant.json --seed 311 --rules examples/boosts.json --inputs examples/run.json --ticks 1975)
RAYON_NUM_THREADS=1 "$tmp/debug" record "$tmp/debug.ltln" "${args[@]}"
RAYON_NUM_THREADS=4 "$tmp/release" record "$tmp/release.ltln" "${args[@]}"
cmp "$tmp/debug.ltln" "$tmp/release.ltln"
"$tmp/release" branch "$tmp/debug.ltln" 121 "$tmp/branch.ltln" --ticks 800
"$tmp/debug" verify "$tmp/branch.ltln"
RAYON_NUM_THREADS=1 "$tmp/debug" record "$tmp/roles.ltln" --mode Hill --rules examples/roaming-hill.json --seed 19 --ticks 1800 --bots
RAYON_NUM_THREADS=4 "$tmp/release" verify "$tmp/roles.ltln"
echo "Cross-build timeline checks passed."
