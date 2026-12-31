#!/usr/bin/env bash
set -euo pipefail

# Build a Debian package for Carambola.
# Usage: build-deb.sh [path-to-release-binary] [output-directory]

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
BINARY=${1:-"$ROOT_DIR/target/release/carambola"}
OUTPUT_DIR=${2:-"$ROOT_DIR/../dist"}
VERSION=${CARAMBOLA_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1 | tr -d '\r')}
ARCHITECTURE=amd64

if [[ ! -x "$BINARY" ]]; then
    echo "error: release binary not found or not executable: $BINARY" >&2
    echo "Build it first with: cargo build --release --locked" >&2
    exit 1
fi
if [[ -z "$VERSION" ]]; then
    echo "error: could not determine Carambola version" >&2
    exit 1
fi

STAGING_DIR=$(mktemp -d)
trap 'rm -rf "$STAGING_DIR"' EXIT

install -Dm755 "$BINARY" "$STAGING_DIR/usr/bin/carambola"
install -Dm644 "$ROOT_DIR/packaging/linux/io.carambola.Carambola.desktop" \
    "$STAGING_DIR/usr/share/applications/io.carambola.Carambola.desktop"
install -Dm644 "$ROOT_DIR/packaging/linux/io.carambola.Carambola.metainfo.xml" \
    "$STAGING_DIR/usr/share/metainfo/io.carambola.Carambola.metainfo.xml"
install -Dm644 "$ROOT_DIR/packaging/linux/copyright" \
    "$STAGING_DIR/usr/share/doc/carambola/copyright"

for SIZE in 16x16 24x24 32x32 48x48 64x64 256x256; do
    install -Dm644 "$ROOT_DIR/packaging/linux/icons/$SIZE/apps/io.carambola.Carambola.png" \
        "$STAGING_DIR/usr/share/icons/hicolor/$SIZE/apps/io.carambola.Carambola.png"
done

INSTALLED_SIZE=$(du -sk "$STAGING_DIR" | cut -f1)
mkdir -p "$STAGING_DIR/DEBIAN"
cat > "$STAGING_DIR/DEBIAN/control" <<EOF
Package: carambola
Version: $VERSION
Section: graphics
Priority: optional
Architecture: $ARCHITECTURE
Installed-Size: $INSTALLED_SIZE
Maintainer: Ahmet Furkan Sayan <21010310065@ogrenci.bartin.edu.tr>
Homepage: https://github.com/ahmetfsyn/carambola
Depends: libc6 (>= 2.35), libfontconfig1, libfreetype6, libx11-6, libx11-xcb1, libxcb1, libxcursor1, libxi6, libxkbcommon0, libxkbcommon-x11-0, libxrandr2, libwayland-client0, libegl1, libgl1
Recommends: xdg-desktop-portal, zenity | kdialog, tesseract-ocr, tesseract-ocr-eng, desktop-file-utils
Suggests: libnotify-bin
Description: Screenshot and annotation tool
 Carambola captures a display, lets the user select a region, and annotates
 the selection with pen, arrow, rectangle, triangle, ellipse, text, and
 mosaic tools before copying or saving the result as PNG.
 .
 X11 sessions use direct X11 capture and XGrabKey global shortcuts. Wayland
 sessions use the XDG Desktop Portal Screenshot and GlobalShortcuts
 interfaces where the desktop provides them.
EOF

cat > "$STAGING_DIR/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
cat > "$STAGING_DIR/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
    gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor || true
fi
EOF
chmod 755 "$STAGING_DIR/DEBIAN/postinst" "$STAGING_DIR/DEBIAN/postrm"

mkdir -p "$OUTPUT_DIR"
PACKAGE="$OUTPUT_DIR/carambola_${VERSION}_${ARCHITECTURE}.deb"
dpkg-deb --root-owner-group --build "$STAGING_DIR" "$PACKAGE" >/dev/null
echo "Built $PACKAGE"
dpkg-deb --info "$PACKAGE" | sed -n '1,14p'
