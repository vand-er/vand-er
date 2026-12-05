#!/usr/bin/env bash
# Builds the browser version and pushes it to itch.io with butler.
#
#   driftmoor/web/push_itch.sh             build, then push dist/web
#   driftmoor/web/push_itch.sh --no-build  push the dist/web already built
#   driftmoor/web/push_itch.sh --dry-run   build and check butler, but don't push
#
# Needs BUTLER_API_KEY (an itch.io API key: itch.io -> Settings -> API keys), unless
# `butler login` was run on this machine. Installs butler into ~/.local/bin if missing.
# Target: weedpeninmypocket/driftmoor, channel html5. Override with ITCH_TARGET.
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
TARGET="${ITCH_TARGET:-weedpeninmypocket/driftmoor:html5}"
BUILD=1
DRY=0
for arg in "$@"; do
    case "$arg" in
        --no-build) BUILD=0 ;;
        --dry-run) DRY=1 ;;
        *) echo "unknown option: $arg" >&2; exit 2 ;;
    esac
done

if ! command -v butler >/dev/null 2>&1; then
    BIN="$HOME/.local/bin"
    if [ ! -x "$BIN/butler" ]; then
        echo "Installing butler into $BIN..."
        mkdir -p "$BIN"
        TMP="$(mktemp -d)"
        curl -fsSL -o "$TMP/butler.zip" https://broth.itch.zone/butler/linux-amd64/LATEST/archive/default
        python3 -c "import zipfile,sys; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])" "$TMP/butler.zip" "$TMP/b"
        install -m 755 "$TMP/b/butler" "$BIN/butler"
        rm -rf "$TMP"
    fi
    export PATH="$BIN:$PATH"
fi
butler -V

if [ "$BUILD" = 1 ]; then
    "$ROOT/driftmoor/web/build_web.sh"
fi
[ -f "$ROOT/dist/web/index.html" ] || { echo "dist/web/index.html missing: build first" >&2; exit 1; }

VERSION="$(git -C "$ROOT" rev-parse --short HEAD)"
if [ "$DRY" = 1 ]; then
    echo "Dry run: would push $ROOT/dist/web to $TARGET as $VERSION"
    exit 0
fi
# butler diffs against the last push, so only changed bytes are uploaded.
butler push "$ROOT/dist/web" "$TARGET" --userversion "$VERSION"
butler status "${TARGET%%:*}"
