#!/usr/bin/env bash
# Package a built .app into Payload/<App>.app and zip it into an unsigned IPA.
#   Scripts/package-ipa.sh <path/to/PhiEditor.app> <out.ipa>
set -euo pipefail
APP="${1:?usage: package-ipa.sh <App.app> <out.ipa>}"
OUT="${2:?usage: package-ipa.sh <App.app> <out.ipa>}"
if [ ! -d "$APP" ]; then
  echo "FAIL: $APP is not an .app bundle" >&2
  exit 1
fi
NAME="$(basename "$APP")"
STAGE="$(mktemp -d)"
trap 'rm -rf "$STAGE"' EXIT
mkdir -p "$STAGE/Payload"
cp -R "$APP" "$STAGE/Payload/$NAME"
mkdir -p "$(dirname "$OUT")"
rm -f "$OUT"
( cd "$STAGE" && zip -qry "$OUT" Payload )
echo "packaged $OUT"
