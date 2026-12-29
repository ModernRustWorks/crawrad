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

# A program asks for the C library it was built with, or a newer one. Built on a
# newer system the IDE ended at once on Ubuntu 24.04 (#563). 2.35 is Ubuntu 22.04's.
OLDEST=2.35
for bin in "$BUNDLE"/crawrad-*; do
  asks="$(objdump -T "$bin" 2>/dev/null | grep -oE 'GLIBC_[0-9.]+' | cut -d_ -f2 | sort -uV | tail -1 || true)"
  if [ "$(printf '%s\n' "$OLDEST" "${asks:-0}" | sort -V | tail -1)" != "$OLDEST" ]; then
    echo "error: $(basename "$bin") asks for glibc $asks; build it on a system with $OLDEST" >&2
    exit 1
  fi
done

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
# The projects build with the crates that come here, and an AppImage is mounted under
# /tmp with another name at each start. So the first start keeps a copy, and the IDE
# always runs from it; a newer package takes the older one's place.
cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")/usr/lib/crawrad"
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/CrawRAD"
KEPT="$DATA/app-$(cat "$HERE/PACKAGE")"
if [ ! -x "$KEPT/crawrad-ide" ]; then
  mkdir -p "$DATA"
  NEW="$(mktemp -d "$DATA/new-XXXXXX")"
  if cp -a "$HERE/." "$NEW" && chmod 755 "$NEW" && mv -T "$NEW" "$KEPT"; then
    for old in "$DATA"/app-*; do
      [ "$old" = "$KEPT" ] || rm -rf "$old"
    done
  else
    # No room for the copy: the IDE still opens, from where it is
    rm -rf "$NEW"
    [ -x "$KEPT/crawrad-ide" ] || KEPT="$HERE"
  fi
fi
exec "$KEPT/crawrad-ide" "$@"
EOF
cksum "$BUNDLE/crawrad-ide" | awk -v v="$VERSION" '{ print v "-" $1 }' > "$APPDIR/usr/lib/crawrad/PACKAGE"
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
