#!/usr/bin/env bash
# Check the library and the example consumer against an installed SDK without linking the game.
# RUSTC must be the exact compiler distribution used to build the SDK, not just the same version.
set -eu
sdk=${1:?usage: RUSTC=/path/to/sdk/rustc tools/check-sdk.sh /path/to/sdk}
root=$(cd "$(dirname "$0")/.." && pwd)
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
flags=(--edition=2024 --crate-type=rlib --emit=metadata -C prefer-dynamic -L "dependency=$sdk/deps" -L "dependency=$sdk/host" --extern "mod_api=$sdk/deps/libmod_api.rmeta")
"${RUSTC:-rustc}" "${flags[@]}" --crate-name horizon_core_api "$root/mod/src/lib.rs" -o "$scratch/libhorizon_core_api.rmeta"
"${RUSTC:-rustc}" "${flags[@]}" --crate-name hca_consumer --extern "horizon_core_api=$scratch/libhorizon_core_api.rmeta" "$root/examples/consumer/src/lib.rs" -o "$scratch/libhca_consumer.rmeta"
