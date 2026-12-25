#!/usr/bin/env bash
# Run the Rust core tests, the Swift logic tests and (optionally) the real
# sample regression.
#   PHI_SAMPLES_DIR=/path/to/samples Scripts/test-all.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

echo "==> cargo test"
cargo test --lib --tests

if [ -n "${PHI_SAMPLES_DIR:-}" ]; then
  echo "==> sample regression ($PHI_SAMPLES_DIR)"
  PHI_SAMPLES_DIR="$PHI_SAMPLES_DIR" cargo test --test sample_regression -- --nocapture
fi

if command -v swift >/dev/null 2>&1 || [ -f "$ROOT/.toolchain/swift-6.4.4-RELEASE-ubuntu24.04/usr/bin/swift" ]; then
  echo "==> swift test (EditorCore)"
  # shellcheck disable=SC1091
  [ -f "$ROOT/Scripts/env.sh" ] && source "$ROOT/Scripts/env.sh"
  Scripts/build-core.sh linux >/dev/null
  export PHI_CORE_LIB_DIR="$ROOT/Core/lib/linux"
  swift test
fi
