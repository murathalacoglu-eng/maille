#!/usr/bin/env bash
# Packs Maille's Claude Desktop extension, dist/Maille-<version>.mcpb: the manifest
# (assistants/mcpb/manifest.json), the icon, and the assistants' helper as the app ships it
# (signed, so the app trusts it), which relays to the installed Maille. Run after
# bundle-macos.sh (and sign-macos.sh): it takes the helper from target/bundle/Maille.app,
# made universal when the Intel build is there too. Elsewhere, pass the helper:
#   scripts/mcpb.sh path/to/maille-mcp
set -euo pipefail
cd "$(dirname "$0")/.."
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
HELPER="${1:-}"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
mkdir -p "$scratch/server" dist
if [ -z "$HELPER" ]; then
  arm=target/bundle/Maille.app/Contents/MacOS/maille-mcp
  intel=target/bundle-x86_64-apple-darwin/Maille.app/Contents/MacOS/maille-mcp
  [ -f "$arm" ] || { echo "error: no $arm: run scripts/bundle-macos.sh first" >&2; exit 1; }
  if [ -f "$intel" ]; then
    lipo -create "$arm" "$intel" -output "$scratch/server/maille-mcp"
    # Joined, the two need signing again, as the helper.
    MAILLE_SIGN_IDENTIFIER=io.github.murathalacoglu_eng.maille.mcp scripts/sign-macos.sh "$scratch/server/maille-mcp"
  else
    cp "$arm" "$scratch/server/maille-mcp"
  fi
else
  cp "$HELPER" "$scratch/server/$(basename "$HELPER")"
fi
sed "s/@VERSION@/$VERSION/" assistants/mcpb/manifest.json >"$scratch/manifest.json"
cp assets/app-icons/maille-light.png "$scratch/icon.png"
out="$PWD/dist/Maille-$VERSION.mcpb"
rm -f "$out"
(cd "$scratch" && zip -qr -X "$out" manifest.json icon.png server)
echo "Packed $out"
