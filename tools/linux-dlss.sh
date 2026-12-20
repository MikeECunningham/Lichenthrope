#!/usr/bin/env bash
# Run with an existing local NVIDIA DLSS SDK. Keep third-party files outside the project.
set -euo pipefail
cd "$(dirname "$0")/.."
sdk=${DLSS_SDK:-"$HOME/.cache/hookshot-builder/ngx-sdk"}
if [[ ! -f "$sdk/include/nvsdk_ngx.h" ]]; then
    echo "Set DLSS_SDK to a local DLSS SDK containing include/nvsdk_ngx.h" >&2
    exit 2
fi
sdk=$(cd "$sdk" && pwd -P)
export VULKAN_SDK=${VULKAN_SDK:-"$PWD/../overgrowth-online/Libraries/Vulkan-Headers-1.4.350"}
if [[ ! -f "$VULKAN_SDK/include/vulkan/vulkan.h" ]]; then
    echo "Set VULKAN_SDK to a directory containing include/vulkan/vulkan.h" >&2
    exit 2
fi
if [[ -f "$sdk/lib/Linux_x86_64/libnvsdk_ngx.a" ]]; then
    export DLSS_SDK="$sdk"
elif [[ -f "$sdk/lib/libnvsdk_ngx.a" && -d "$sdk/runtime" ]]; then
    stage=$(mktemp -d)
    trap 'rm -rf -- "$stage"' EXIT
    mkdir -p "$stage/lib/Linux_x86_64"
    ln -s "$sdk/include" "$stage/include"
    ln -s "$sdk/lib/libnvsdk_ngx.a" "$stage/lib/Linux_x86_64/libnvsdk_ngx.a"
    ln -s "$sdk/runtime" "$stage/lib/Linux_x86_64/rel"
    export DLSS_SDK="$stage"
else
    echo "No Linux x86-64 NGX library found in $sdk/lib" >&2
    exit 2
fi
export LICHENTHROPE_DLSS=${LICHENTHROPE_DLSS:-quality} WGPU_BACKEND=vulkan
cargo run -p lichenthrope --locked --features raytracing,dlss --bin lichenthrope-prototype -- "$@"
