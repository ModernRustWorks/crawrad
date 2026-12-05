#!/usr/bin/env bash
# CrawRAD — Linux packages: a tar.gz and an AppImage of the same bundle.
#   python3 tools/bundle/bundle.py
#   VERSION=0.1.0 installer/linux/package.sh
# The AppImage step needs `appimagetool` on PATH; without it only the tar.gz is made.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
VERSION="${VERSION:-0.0.0-dev}"
BUNDLE="${BUNDLE:-$ROOT/target/bundle/CrawRAD}"
OUT="$ROOT/target/installer"
mkdir -p "$OUT"

tar -C "$(dirname "$BUNDLE")" -czf "$OUT/CrawRAD-$VERSION-linux-x64.tar.gz" "$(basename "$BUNDLE")"
echo "made $OUT/CrawRAD-$VERSION-linux-x64.tar.gz"

if ! command -v appimagetool >/dev/null; then
  echo "appimagetool not found: AppImage skipped"
  exit 0
fi

APPDIR="$ROOT/target/installer/CrawRAD.AppDir"
rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/lib"
cp -a "$BUNDLE" "$APPDIR/usr/lib/crawrad"
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/lib/crawrad/crawrad-ide" "$@"
EOF
chmod +x "$APPDIR/AppRun"
cat > "$APPDIR/crawrad.desktop" <<'EOF'
[Desktop Entry]
Type=Application
Name=CrawRAD
Comment=Visual RAD IDE for Rust
Exec=crawrad-ide
Icon=crawrad
Categories=Development;IDE;
EOF
# The icon. It is NOT a file we keep: the icon of record is the `.ico` the
# executable carries, and the PNG is made from it here, so the two cannot
# drift. This used to copy a `crawrad.png` that has never existed in this
# repository, with `2>/dev/null || echo warning` wrapped around it -- so every
# AppImage ever built went out with no icon and the step stayed green (#147).
# It is a hard failure now: an AppImage with no icon is not a package we ship.
python3 "$ROOT/tools/bundle/ico_to_png.py" "$ROOT/crates/crawrad-ide/crawrad.ico" "$APPDIR/crawrad.png"
# appimagetool also looks for the icon under the usual icon theme path.
ICONDIR="$APPDIR/usr/share/icons/hicolor/256x256/apps"
mkdir -p "$ICONDIR"
cp "$APPDIR/crawrad.png" "$ICONDIR/crawrad.png"
ARCH=x86_64 appimagetool "$APPDIR" "$OUT/CrawRAD-$VERSION-x86_64.AppImage"
echo "made $OUT/CrawRAD-$VERSION-x86_64.AppImage"
