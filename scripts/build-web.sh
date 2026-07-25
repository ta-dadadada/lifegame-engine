#!/usr/bin/env bash

set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="$(cd "${script_dir}/.." && pwd)"

cd "${project_root}/crates/life-wasm"
wasm-pack build \
  --target web \
  --release \
  --out-dir "${project_root}/dist/wasm" \
  --out-name life_wasm
