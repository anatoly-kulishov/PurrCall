#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
npm run build
npm run tauri build
echo "Artifacts in src-tauri/target/release/bundle/"
