#!/usr/bin/env bash
# Notarizes a signed Maille.app or disk image with Apple and staples the ticket to it,
# so it opens on any Mac without a warning, even offline.
# Signs in to Apple with an App Store Connect API key when MAILLE_NOTARY_KEY (the .p8
# file), MAILLE_NOTARY_KEY_ID and MAILLE_NOTARY_ISSUER are set, as the release workflow
# does (.github/workflows/macos.yml). Otherwise with the notarytool keychain profile in
# MAILLE_NOTARY_PROFILE (default: maille); make one with
# `xcrun notarytool store-credentials maille --apple-id <id> --team-id <team>`.
set -euo pipefail
TARGET="$1"
if [ -n "${MAILLE_NOTARY_KEY:-}" ]; then
  : "${MAILLE_NOTARY_KEY_ID:?MAILLE_NOTARY_KEY_ID is not set}"
  : "${MAILLE_NOTARY_ISSUER:?MAILLE_NOTARY_ISSUER is not set}"
  AUTH=(--key "$MAILLE_NOTARY_KEY" --key-id "$MAILLE_NOTARY_KEY_ID" --issuer "$MAILLE_NOTARY_ISSUER")
else
  AUTH=(--keychain-profile "${MAILLE_NOTARY_PROFILE:-maille}")
fi
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

# An app goes up zipped; a disk image as it is.
case "$TARGET" in
  *.app)
    UPLOAD="$WORK/$(basename "$TARGET" .app).zip"
    ditto -c -k --keepParent "$TARGET" "$UPLOAD"
    ;;
  *) UPLOAD="$TARGET" ;;
esac

echo "Notarizing $(basename "$TARGET") (usually a minute or two)…"
RESULT="$(xcrun notarytool submit "$UPLOAD" "${AUTH[@]}" --wait --timeout 30m --output-format json)"
STATUS="$(printf '%s' "$RESULT" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("status",""))')"
ID="$(printf '%s' "$RESULT" | python3 -c 'import json,sys; print(json.load(sys.stdin).get("id",""))')"
if [ "$STATUS" != "Accepted" ]; then
  echo "Apple did not accept $(basename "$TARGET"): ${STATUS:-no answer}. Its log:" >&2
  [ -n "$ID" ] && xcrun notarytool log "$ID" "${AUTH[@]}" >&2 || true
  exit 1
fi
xcrun stapler staple "$TARGET" >/dev/null
echo "Notarized and stapled $(basename "$TARGET")"
