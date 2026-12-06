#!/usr/bin/env bash
set -euo pipefail

# Bitig — Real Debian / Pardus / Ubuntu .deb package builder
# Targets: Pardus 23/25 (GNOME & XFCE), Ubuntu 22.04+, Debian 12+
# Does NOT require sudo (uses dpkg-deb --root-owner-group).

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"

PKG_NAME="bitig"
PKG_VERSION="${PKG_VERSION:-0.2.0}"
PKG_ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
OUT_DIR="${ROOT_DIR}/dist"
STAGE_DIR="$(mktemp -d "${TMPDIR:-/tmp}/bitig-deb.XXXXXX")"
trap 'rm -rf "${STAGE_DIR}"' EXIT

echo "==> [1/4] Building Rust core (${PKG_NAME}-core) in release mode..."
(cd "${ROOT_DIR}" && cargo build --release --package bitig-core)

SO_PATH="${ROOT_DIR}/target/release/libbitig_core.so"
if [[ ! -f "${SO_PATH}" ]]; then
    echo "ERROR: ${SO_PATH} not found after cargo build." >&2
    exit 1
fi

echo "==> [2/4] Staging Debian package tree..."
PKG_ROOT="${STAGE_DIR}/${PKG_NAME}_${PKG_VERSION}_${PKG_ARCH}"
install -d -m 0755 \
    "${PKG_ROOT}/DEBIAN" \
    "${PKG_ROOT}/usr/lib/bitig" \
    "${PKG_ROOT}/usr/libexec" \
    "${PKG_ROOT}/usr/share/ibus/component" \
    "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps" \
    "${PKG_ROOT}/usr/share/doc/bitig"

install -m 0644 "${SO_PATH}" "${PKG_ROOT}/usr/lib/bitig/libbitig_core.so"
install -m 0755 "${ROOT_DIR}/linux/ibus/ibus-engine-bitig" "${PKG_ROOT}/usr/libexec/ibus-engine-bitig"
install -m 0644 "${ROOT_DIR}/linux/ibus/bitig.xml" "${PKG_ROOT}/usr/share/ibus/component/bitig.xml"
install -m 0644 "${ROOT_DIR}/linux/ibus/icons/bitig.svg" "${PKG_ROOT}/usr/share/icons/hicolor/scalable/apps/bitig.svg"
install -m 0644 "${ROOT_DIR}/LICENSE" "${PKG_ROOT}/usr/share/doc/bitig/LICENSE"
install -m 0644 "${ROOT_DIR}/DATA-LICENSE.md" "${PKG_ROOT}/usr/share/doc/bitig/DATA-LICENSE.md"
install -m 0644 "${ROOT_DIR}/README.md" "${PKG_ROOT}/usr/share/doc/bitig/README.md"

INSTALLED_SIZE="$(du -sk "${PKG_ROOT}/usr" | awk '{print $1}')"

cat > "${PKG_ROOT}/DEBIAN/control" <<EOF
Package: ${PKG_NAME}
Version: ${PKG_VERSION}
Section: utils
Priority: optional
Architecture: ${PKG_ARCH}
Installed-Size: ${INSTALLED_SIZE}
Depends: ibus, python3 (>= 3.8), python3-gi, gir1.2-ibus-1.0
Recommends: ibus-gtk3, im-config
Maintainer: Cagatay Sama <bitig@cagataysama.com>
Homepage: https://github.com/wwardaww/bitig
Description: Bitig — Turkic Input Method Engine (Chagatai, Ottoman, Old Turkic)
 Bitig is an offline, layout-agnostic Input Method Engine (IME) for IBus.
 Works seamlessly on top of Turkish Q, Turkish F, Azerbaijani, and English
 QWERTY physical keyboards to type Classical Chagatai, Ottoman Turkish, and
 Old Turkic (Orkhon Runes, U+10C00-U+10C48) in any desktop application.
 Compatible with Pardus 23/25 (GNOME & XFCE), Ubuntu 22.04+, and Debian 12+.
EOF
chmod 0644 "${PKG_ROOT}/DEBIAN/control"

cat > "${PKG_ROOT}/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e

if [ "$1" = "configure" ]; then
    if command -v ibus >/dev/null 2>&1; then
        ibus write-cache --system >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || true
    fi
fi

exit 0
EOF
chmod 0755 "${PKG_ROOT}/DEBIAN/postinst"

cat > "${PKG_ROOT}/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e

if [ "$1" = "remove" ] || [ "$1" = "purge" ]; then
    if command -v ibus >/dev/null 2>&1; then
        ibus write-cache --system >/dev/null 2>&1 || true
    fi
    if command -v gtk-update-icon-cache >/dev/null 2>&1; then
        gtk-update-icon-cache -q -t -f /usr/share/icons/hicolor >/dev/null 2>&1 || true
    fi
fi

exit 0
EOF
chmod 0755 "${PKG_ROOT}/DEBIAN/postrm"

echo "==> [3/4] Building .deb archive..."
mkdir -p "${OUT_DIR}"
DEB_PATH="${OUT_DIR}/${PKG_NAME}_${PKG_VERSION}_${PKG_ARCH}.deb"
dpkg-deb --root-owner-group --build "${PKG_ROOT}" "${DEB_PATH}"

echo "==> [4/4] Package built successfully: ${DEB_PATH}"
ls -lh "${DEB_PATH}"
