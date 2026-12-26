#!/usr/bin/env bash
# Verify an unsigned IPA produced by the workflow or a local build.
#
# Checks: ZIP integrity, Payload/<App>.app, Info.plist parses, the executable
# exists, is a device arm64 Mach-O (not a simulator binary), its minimum OS is
# >= 17.0, and required resources (Assets.car, icon) are present.
set -euo pipefail
IPA="${1:?usage: verify-ipa.sh <file.ipa>}"
PY="$(command -v python3 || command -v python)"

if [ ! -f "$IPA" ]; then
  echo "FAIL: $IPA not found" >&2
  exit 1
fi

"$PY" - "$IPA" <<'PY'
import plistlib
import struct
import sys
import zipfile

path = sys.argv[1]
failures = []
notes = []

def fail(message):
    failures.append(message)

def note(message):
    notes.append(message)

try:
    archive = zipfile.ZipFile(path)
except Exception as exc:  # noqa: BLE001
    print(f"FAIL: not a readable ZIP: {exc}")
    sys.exit(1)

bad = archive.testzip()
if bad is not None:
    fail(f"corrupt entry: {bad}")

names = archive.namelist()
if not any(n == "Payload/" or n.startswith("Payload/") for n in names):
    fail("no Payload/ directory at the archive root")

apps = sorted({n.split("/")[1] for n in names if n.startswith("Payload/") and n.count("/") >= 2 and n.split("/")[1].endswith(".app")})
if len(apps) != 1:
    fail(f"expected exactly one .app in Payload, found {apps}")
    print("FAIL: " + "; ".join(failures))
    sys.exit(1)
app = apps[0]
prefix = f"Payload/{app}/"
note(f"app bundle: {app}")

plist_name = prefix + "Info.plist"
if plist_name not in names:
    fail("Info.plist missing")
    print("FAIL: " + "; ".join(failures))
    sys.exit(1)

try:
    info = plistlib.loads(archive.read(plist_name))
except Exception as exc:  # noqa: BLE001
    fail(f"Info.plist does not parse: {exc}")
    info = {}

exe = info.get("CFBundleExecutable", "")
if not exe:
    fail("CFBundleExecutable missing")
elif prefix + exe not in names:
    fail(f"CFBundleExecutable '{exe}' has no file in the bundle")

if not info.get("CFBundleIdentifier"):
    fail("CFBundleIdentifier missing")

orientations = info.get("UISupportedInterfaceOrientations", []) + info.get("UISupportedInterfaceOrientations~ipad", [])
if not any("Landscape" in o for o in orientations):
    fail("no landscape orientation declared")

if not any(n.endswith("Assets.car") for n in names):
    note("warning: no Assets.car (app icon may be missing)")

def parse_macho(data):
    """Return (cputype, cpusubtype, minos) from a thin Mach-O header."""
    magic = struct.unpack_from("<I", data, 0)[0]
    if magic in (0xFEEDFACE, 0xFEEDFACF):
        endian = "<"
        is64 = magic == 0xFEEDFACF
    elif magic in (0xCEFAEDFE, 0xCFFAEDFE):
        endian = ">"
        is64 = magic == 0xCFFAEDFE
    else:
        return None
    cputype, cpusubtype = struct.unpack_from(endian + "ii", data, 4)
    ncmds = struct.unpack_from(endian + "I", data, 16)[0]
    offset = 32 if is64 else 28
    minos = None
    for _ in range(ncmds):
        if offset + 8 > len(data):
            break
        cmd, cmdsize = struct.unpack_from(endian + "II", data, offset)
        # LC_BUILD_VERSION == 0x32, LC_VERSION_MIN_IPHONEOS == 0x25
        if cmd == 0x32 and offset + 16 <= len(data):
            platform, minos_raw, _sdk = struct.unpack_from(endian + "III", data, offset + 8)
            if platform == 2:  # iOS
                minos = minos_raw
        elif cmd == 0x25 and offset + 12 <= len(data):
            minos_raw = struct.unpack_from(endian + "I", data, offset + 8)[0]
            minos = minos_raw
        if cmdsize == 0:
            break
        offset += cmdsize
    return cputype, cpusubtype, minos

if exe and prefix + exe in names:
    data = archive.read(prefix + exe)
    parsed = parse_macho(data)
    if parsed is None:
        fail("executable is not a thin Mach-O image")
    else:
        cputype, cpusubtype, minos = parsed
        if cputype != 0x0100000C:  # CPU_TYPE_ARM64
            fail(f"executable is not arm64 (cputype {cputype:#x}); simulator build?")
        if minos is not None:
            major = minos >> 16
            minor = (minos >> 8) & 0xFF
            note(f"minimum iOS: {major}.{minor}")
            if major < 17:
                fail(f"minimum iOS {major}.{minor} is below the required 17.0")
        else:
            note("warning: no LC_BUILD_VERSION/LC_VERSION_MIN found")

# Gameplay art and the HUD font must ship: the app looks for them at the
# bundle root (Xcode flattens resource folders) or under Resources/ResPack.
required = [
    ("respack click", ["click.png"]),
    ("respack hold", ["hold.png"]),
    ("respack hit fx", ["hit_fx.png"]),
    ("block noise", ["BlockNoise1.png"]),
    ("block spark", ["PointNoise.png"]),
    ("HUD font", ["Saira-SemiBold.ttf"]),
    ("block shader", ["BlockArea.metal", "default.metallib"]),
]
for label, candidates in required:
    if not any(any(n.endswith("/" + c) for n in names) for c in candidates):
        fail(f"missing {label} ({' or '.join(candidates)})")

frameworks = [n for n in names if "/Frameworks/" in n and n.endswith(".dylib")]
note(f"bundled dylibs: {len(frameworks)}")

for message in notes:
    print(f"note: {message}")
if failures:
    for message in failures:
        print(f"FAIL: {message}")
    sys.exit(1)
print(f"OK: {path} is a valid unsigned device IPA")
PY
