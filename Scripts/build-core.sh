#!/usr/bin/env bash
# Build the Rust chart core as a static library for one platform.
#
#   Scripts/build-core.sh ios    -> Core/lib/ios/libphi_core.a    (aarch64-apple-ios)
#   Scripts/build-core.sh linux  -> Core/lib/linux/libphi_core.a  (host, for tests)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PLATFORM="${1:-ios}"

case "$PLATFORM" in
  ios)
    TARGET="aarch64-apple-ios"
    OUT="$ROOT/Core/lib/ios"
    ;;
  linux|host)
    TARGET=""
    OUT="$ROOT/Core/lib/linux"
    ;;
  *)
    echo "usage: $0 [ios|linux]" >&2
    exit 2
    ;;
esac

mkdir -p "$OUT"
cd "$ROOT"
if [ -n "$TARGET" ]; then
  rustup target add "$TARGET" >/dev/null 2>&1 || true
  cargo build --release --lib --target "$TARGET"
  cp "target/$TARGET/release/libphi_core.a" "$OUT/libphi_core.a"
else
  cargo build --release --lib
  cp "target/release/libphi_core.a" "$OUT/libphi_core.a"
fi

echo "built $OUT/libphi_core.a"
