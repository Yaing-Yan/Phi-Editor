#!/usr/bin/env bash
# Build an unsigned device IPA locally.
#
# Uses xtool when the Darwin SDK is installed (see `xtool setup`), otherwise
# falls back to XcodeGen + xcodebuild when a Mac with Xcode is available.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> building the Rust core for iOS arm64"
Scripts/build-core.sh ios

IPA="$ROOT/Phi-Editor-unsigned.ipa"

if command -v xtool >/dev/null 2>&1 && [ -n "${PHI_USE_XTOOL:-}" ]; then
  echo "==> building with xtool"
  xtool dev build --configuration release --ipa --triple arm64-apple-ios
  found="$(find . -name '*.ipa' -newer Core/lib/ios/libphi_core.a 2>/dev/null | head -1 || true)"
  if [ -z "$found" ]; then
    echo "FAIL: xtool did not produce an .ipa" >&2
    exit 1
  fi
  cp "$found" "$IPA"
elif command -v xcodegen >/dev/null 2>&1 && command -v xcodebuild >/dev/null 2>&1; then
  echo "==> building with XcodeGen + xcodebuild"
  PHI_EXPORT_CORE_PRODUCT=1 PHI_CORE_LIB_DIR="$ROOT/Core/lib/ios" xcodegen generate
  xcodebuild \
    -project PhiEditor.xcodeproj \
    -scheme PhiEditor \
    -configuration Release \
    -sdk iphoneos \
    -destination 'generic/platform=iOS' \
    -derivedDataPath "$ROOT/build/DerivedData" \
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY="" \
    build
  APP="$(find "$ROOT/build/DerivedData/Build/Products/Release-iphoneos" -maxdepth 1 -name '*.app' | head -1)"
  if [ -z "$APP" ]; then
    echo "FAIL: no .app was produced" >&2
    exit 1
  fi
  Scripts/package-ipa.sh "$APP" "$IPA"
else
  echo "FAIL: neither xtool (with PHI_USE_XTOOL=1) nor xcodegen/xcodebuild is available." >&2
  echo "      On Linux with the Darwin SDK: PHI_USE_XTOOL=1 Scripts/build-ipa.sh" >&2
  echo "      On macOS: brew install xcodegen && Scripts/build-ipa.sh" >&2
  exit 1
fi

echo "==> verifying $IPA"
Scripts/verify-ipa.sh "$IPA"
echo "OK: $IPA"
