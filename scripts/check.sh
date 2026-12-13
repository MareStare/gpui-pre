#!/usr/bin/env bash
# Lints and tests every crate of the workspace. The tests of each crate need
# its `test-support` feature. The tests of `gpui-pre-wgpu` also need
# `font-kit`.
set -euo pipefail

cd "$(dirname "$0")/.."

features=(
    gpui-pre/test-support
    gpui-pre-apple/test-support
    gpui-pre-d3d11/test-support
    gpui-pre-linux/test-support
    gpui-pre-macos/test-support
    gpui-pre-wgpu/test-support
    gpui-pre-wgpu/font-kit
    gpui-pre-windows/test-support
)
args=(--workspace --all-targets --features "$(IFS=,; echo "${features[*]}")")

cargo clippy "${args[@]}" -- -D warnings
cargo test "${args[@]}" "$@"
