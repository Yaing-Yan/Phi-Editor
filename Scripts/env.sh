#!/usr/bin/env bash
# Source this to use the bundled Swift toolchain on Linux.
#   source Scripts/env.sh
PHI_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
SWIFT_HOME="$PHI_ROOT/.toolchain/swift-6.4.4-RELEASE-ubuntu24.04"
export PATH="$SWIFT_HOME/usr/bin:$PATH"
# Ubuntu build on Arch: libncurses.so.6 is provided by libncursesw.
export LD_LIBRARY_PATH="$PHI_ROOT/.toolchain/lib:$SWIFT_HOME/usr/lib/swift/linux${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
export PHI_CORE_LIB_DIR="${PHI_CORE_LIB_DIR:-$PHI_ROOT/Core/lib/linux}"
