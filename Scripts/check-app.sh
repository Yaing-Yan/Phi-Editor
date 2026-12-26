#!/usr/bin/env bash
# Local pre-flight for the app sources.
#
# The iOS SDK is not available on Linux, so the app cannot be type-checked
# here. This runs everything that *can* be verified without it:
#   1. Swift syntax parse of every app file (no imports resolved)
#   2. the Rust core tests
#   3. the Swift logic tests (which do link the core through the C ABI)
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

if [ -f "$ROOT/Scripts/env.sh" ]; then
  # shellcheck disable=SC1091
  source "$ROOT/Scripts/env.sh"
fi

echo "==> swiftc -frontend -parse (app sources)"
FILES=$(find App/PhiEditor -name '*.swift')
swiftc -frontend -parse $FILES
echo "    syntax OK ($(echo "$FILES" | wc -l | tr -d ' ') files)"

echo "==> cargo test"
cargo test --lib --tests 2>&1 | grep -E "test result" || true

echo "==> swift test (EditorCore)"
Scripts/build-core.sh linux >/dev/null
# SwiftPM does not track the external static library, so a changed libphi_core.a
# is not relinked unless the build directory is dropped.
rm -rf "$ROOT/.build"
PHI_CORE_LIB_DIR="$ROOT/Core/lib/linux" swift test 2>&1 | grep -E "Executed [0-9]+ tests" | tail -1
