#!/usr/bin/env bash
# Build a local Debian amd64 package. No installation, signing or publication.
set -euo pipefail
export LC_ALL=C
repo="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"
source_dir="$repo/desktop/src-tauri"
if [[ "$(uname -s)" != Linux || "$(dpkg --print-architecture)" != amd64 ]]; then
  echo "Debian amd64 packaging requires an amd64 Linux build host" >&2; exit 1
fi
if [[ $# != 1 ]]; then echo "Usage: bash desktop/scripts/package-debian.sh NEW_OUTPUT_DIRECTORY" >&2; exit 1; fi
output="$1"
mkdir -- "$output"
output="$(realpath -- "$output")"
work="$(mktemp -d)"
trap 'rm -rf -- "$work"' EXIT
version="$(python3 - "$source_dir/tauri.conf.json" "$source_dir/Cargo.toml" <<'PY'
import json, re, sys, tomllib
version = json.load(open(sys.argv[1]))["version"]
assert version == tomllib.load(open(sys.argv[2], "rb"))["package"]["version"], "Version mismatch"
assert re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(?:-[0-9A-Za-z]+(?:[.-][0-9A-Za-z]+)*)?", version), "Unsupported version"
print(version.replace("-", "~", 1))
PY
)"
export SPARK_DISTRIBUTION=debian
export CARGO_TARGET_DIR="$work/target"
cargo build --locked --release --target x86_64-unknown-linux-gnu --manifest-path "$source_dir/Cargo.toml"
binary="$CARGO_TARGET_DIR/x86_64-unknown-linux-gnu/release/SPARK"
readelf -h "$binary" | grep -q 'Advanced Micro Devices X86-64'
root="$work/package"
install -Dm755 "$binary" "$root/usr/bin/spark"
install -Dm644 "$source_dir/icons/icon.png" "$root/usr/share/icons/hicolor/256x256/apps/io.github.nyxasteria.spark.png"
install -Dm644 "$repo/LICENSE" "$root/usr/share/doc/spark-desktop/copyright"
install -d "$root/DEBIAN" "$root/usr/share/applications" "$work/debian"
cat > "$root/usr/share/applications/io.github.nyxasteria.spark.desktop" <<'DESKTOP'
[Desktop Entry]
Type=Application
Name=SPARK
Comment=Package and USB distribution utility
Exec=/usr/bin/spark
Icon=io.github.nyxasteria.spark
Terminal=false
Categories=Utility;
DESKTOP
# Derive native shared-library minimums from the actual linked executable.
# Also list non-linked runtime tools required by discovery/file dialogs.
printf 'Source: spark-desktop\nSection: utils\nPriority: optional\nMaintainer: Nyx-Asteria\n\nPackage: spark-desktop\nArchitecture: amd64\nDescription: SPARK desktop package utility\n' > "$work/debian/control"
linked="$(cd "$work" && dpkg-shlibdeps -O -e"$root/usr/bin/spark")"
[[ "$linked" == shlibs:Depends=* && "$linked" != *$'\n'* ]] || { echo "Unexpected dependency output" >&2; exit 1; }
depends="${linked#shlibs:Depends=}, util-linux, xdg-utils, ca-certificates, xdg-desktop-portal, libwebkit2gtk-4.1-0"
cat > "$root/DEBIAN/control" <<CONTROL
Package: spark-desktop
Version: $version
Architecture: amd64
Maintainer: Nyx-Asteria
Section: utils
Priority: optional
Depends: $depends
Description: SPARK desktop package and USB distribution utility
 Manage repositories, packages, collections and removable installation media.
CONTROL
desktop-file-validate "$root/usr/share/applications/io.github.nyxasteria.spark.desktop"
dpkg-deb --root-owner-group --build "$root" "$output/SPARK-linux-amd64.deb"
dpkg-deb --info "$output/SPARK-linux-amd64.deb"
(cd "$output" && sha256sum SPARK-linux-amd64.deb > SHA256SUMS.txt && sha256sum -c SHA256SUMS.txt)
