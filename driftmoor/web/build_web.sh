#!/usr/bin/env bash
# Builds Driftmoor for the browser and packs it for itch.io:
#   dist/web/            index.html, driftmoor.wasm and the loader scripts (serve this folder)
#   dist/driftmoor-web.zip   the same files, index.html at the root of the zip
# Needs: rustup target add wasm32-unknown-unknown. Uses wasm-opt (binaryen) if installed.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
WEB="$ROOT/driftmoor/web"
OUT="$ROOT/dist/web"
ZIP="$ROOT/dist/driftmoor-web.zip"

cd "$ROOT"
cargo build --release --target wasm32-unknown-unknown -p driftmoor

rm -rf "$OUT" "$ZIP"
mkdir -p "$OUT"
cp "$ROOT/target/wasm32-unknown-unknown/release/driftmoor.wasm" "$OUT/driftmoor.wasm"
cp "$WEB/index.html" "$WEB/mq_js_bundle.js" "$WEB/driftmoor_storage.js" "$OUT/"

if command -v wasm-opt >/dev/null 2>&1; then
    echo "Optimising with wasm-opt..."
    wasm-opt -O2 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext \
        --enable-mutable-globals "$OUT/driftmoor.wasm" -o "$OUT/driftmoor.wasm"
else
    echo "wasm-opt not found; skipping (install binaryen for a smaller file)."
fi

if command -v zip >/dev/null 2>&1; then
    (cd "$OUT" && zip -9 -q -r "$ZIP" .)
else
    python3 - "$OUT" "$ZIP" <<'PY'
import os, sys, zipfile
src, dst = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(dst, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
    for name in sorted(os.listdir(src)):
        z.write(os.path.join(src, name), name)
PY
fi

echo "Built $OUT"
echo "Packed $ZIP ($(du -h "$ZIP" | cut -f1))"
