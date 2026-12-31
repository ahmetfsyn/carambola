#!/usr/bin/env bash
set -euo pipefail

# Build an AppImage for Carambola.
# Usage: build-appimage.sh [path-to-release-binary] [output-directory]
# Requires network access on first run to download appimagetool unless
# APPIMAGETOOL points to an existing appimagetool binary or AppImage.

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
BINARY=${1:-"$ROOT_DIR/target/release/carambola"}
OUTPUT_DIR=${2:-"$ROOT_DIR/../dist"}
VERSION=${CARAMBOLA_VERSION:-$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT_DIR/Cargo.toml" | head -n 1 | tr -d '\r')}
APPIMAGETOOL_URL="https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage"

if [[ ! -x "$BINARY" ]]; then
    echo "error: release binary not found or not executable: $BINARY" >&2
    echo "Build it first with: cargo build --release --locked" >&2
    exit 1
fi
if [[ -z "$VERSION" ]]; then
    echo "error: could not determine Carambola version" >&2
    exit 1
fi
if [[ "$(uname -m)" != "x86_64" ]]; then
    echo "error: AppImage packaging currently targets Linux x86_64 only" >&2
    exit 1
fi

WORK_DIR=$(mktemp -d)
trap 'rm -rf "$WORK_DIR"' EXIT
APPDIR="$WORK_DIR/Carambola.AppDir"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/applications" \
    "$APPDIR/usr/share/metainfo" "$APPDIR/usr/share/icons/hicolor"

install -Dm755 "$BINARY" "$APPDIR/usr/bin/carambola"
install -Dm644 "$ROOT_DIR/packaging/linux/io.carambola.Carambola.desktop" \
    "$APPDIR/usr/share/applications/io.carambola.Carambola.desktop"
install -Dm644 "$ROOT_DIR/packaging/linux/io.carambola.Carambola.metainfo.xml" \
    "$APPDIR/usr/share/metainfo/io.carambola.Carambola.metainfo.xml"
for SIZE in 16x16 24x24 32x32 48x48 64x64 256x256; do
    install -Dm644 "$ROOT_DIR/packaging/linux/icons/$SIZE/apps/io.carambola.Carambola.png" \
        "$APPDIR/usr/share/icons/hicolor/$SIZE/apps/io.carambola.Carambola.png"
done
install -m644 "$ROOT_DIR/packaging/linux/io.carambola.Carambola.desktop" \
    "$APPDIR/io.carambola.Carambola.desktop"
install -m644 "$ROOT_DIR/packaging/linux/icons/256x256/apps/io.carambola.Carambola.png" \
    "$APPDIR/io.carambola.Carambola.png"

# Bundle the libraries that are not part of the base system. Graphics drivers
# (libGL, libEGL, libdrm) stay on the host so the right driver is loaded.
CORE_EXCLUDE='^(ld-linux|libc\.so|libm\.so|libdl\.so|libpthread\.so|librt\.so|libresolv\.so|libgcc_s\.so|libGL\.so|libEGL\.so|libGLX\.so|libGLdispatch\.so|libOpenGL\.so|libglapi\.so|libdrm)'
copy_library() {
    local library=$1 name destination
    name=$(basename "$library")
    if [[ "$name" =~ $CORE_EXCLUDE ]]; then
        return
    fi
    destination="$APPDIR/usr/lib/$name"
    if [[ ! -e "$destination" && -e "$library" ]]; then
        cp -L "$library" "$destination"
        echo "bundled: $name"
    fi
}

collect_ldd_libraries() {
    local path=$1 line library
    ldd "$path" 2>/dev/null | while IFS= read -r line; do
        if [[ "$line" == *"=>"* ]]; then
            library=$(echo "$line" | awk '{print $3}')
            [[ -n "$library" && "$library" != "not" ]] && echo "$library"
        elif [[ "$line" == /* ]]; then
            echo "$line" | awk '{print $1}'
        fi
    done
}

for LIBRARY in $(collect_ldd_libraries "$APPDIR/usr/bin/carambola"); do
    copy_library "$LIBRARY"
done

# Libraries that Slint/winit load with dlopen at runtime. They are not in ldd
# output but are required on a typical desktop; bundle them when present.
DLOPEN_LIBRARIES=(
    libfontconfig.so.1
    libfreetype.so.6
    libxkbcommon.so.0
    libxkbcommon-x11.so.0
    libwayland-client.so.0
    libwayland-egl.so.1
    libwayland-cursor.so.0
    libX11.so.6
    libX11-xcb.so.1
    libXcursor.so.1
    libXi.so.6
    libXrandr.so.2
    libxcb.so.1
    libxcb-xkb.so.1
    libxcb-render.so.0
    libxcb-shm.so.0
)
for NAME in "${DLOPEN_LIBRARIES[@]}"; do
    LIBRARY=$(ldconfig -p 2>/dev/null | awk -v name="$NAME" '$1 == name {print $NF; exit}')
    if [[ -n "$LIBRARY" ]]; then
        copy_library "$LIBRARY"
    fi
done

# Resolve transitive dependencies of everything bundled so far.
for REQUIRED in $(for FILE in "$APPDIR"/usr/lib/*.so*; do [[ -e "$FILE" ]] && collect_ldd_libraries "$FILE"; done); do
    copy_library "$REQUIRED"
done

# Bundle the fontconfig configuration alongside the bundled fontconfig
# library. Fonts themselves stay on the host, as is standard for AppImages.
if [[ -d /etc/fonts ]]; then
    mkdir -p "$APPDIR/etc/fonts"
    cp -a /etc/fonts/. "$APPDIR/etc/fonts/"
fi

cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
export LD_LIBRARY_PATH="$HERE/usr/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
if [ -f "$HERE/etc/fonts/fonts.conf" ]; then
    export FONTCONFIG_FILE="$HERE/etc/fonts/fonts.conf"
    export FONTCONFIG_PATH="$HERE/etc/fonts"
fi
export APPDIR="$HERE"
exec "$HERE/usr/bin/carambola" "$@"
EOF
chmod 755 "$APPDIR/AppRun"

TOOL=${APPIMAGETOOL:-}
if [[ -z "$TOOL" ]]; then
    TOOL_CACHE="${XDG_CACHE_HOME:-$HOME/.cache}/carambola/appimagetool-x86_64.AppImage"
    if [[ ! -x "$TOOL_CACHE" ]]; then
        mkdir -p "$(dirname "$TOOL_CACHE")"
        echo "Downloading appimagetool..."
        curl -fL --retry 3 -o "$TOOL_CACHE" "$APPIMAGETOOL_URL"
        chmod 755 "$TOOL_CACHE"
    fi
    TOOL="$TOOL_CACHE"
fi
if [[ ! -x "$TOOL" ]]; then
    echo "error: appimagetool is not executable: $TOOL" >&2
    exit 1
fi

run_appimagetool() {
    if "$TOOL" --version >/dev/null 2>&1; then
        "$TOOL" "$@"
        return
    fi
    # Containers and restricted runners may not provide FUSE. The AppImage
    # can be extracted and executed without mounting it.
    local extract_dir="$WORK_DIR/tool"
    mkdir -p "$extract_dir"
    (cd "$extract_dir" && "$TOOL" --appimage-extract >/dev/null)
    "$extract_dir/squashfs-root/AppRun" "$@"
}

mkdir -p "$OUTPUT_DIR"
PACKAGE="$OUTPUT_DIR/Carambola-${VERSION}-x86_64.AppImage"
ARCH=x86_64 run_appimagetool --no-appstream "$APPDIR" "$PACKAGE"
chmod 755 "$PACKAGE"
echo "Built $PACKAGE"
ls -lh "$PACKAGE"
