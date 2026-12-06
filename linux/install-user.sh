#!/usr/bin/env bash
set -euo pipefail

# Bitig — Non-sudo local user installation & developer test helper
# Installs libbitig_core.so and ibus-engine-bitig into ~/.local/ for quick
# development testing without touching /usr/.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/.." && pwd)"

echo "==> Building bitig-core (release)..."
(cd "${ROOT_DIR}" && cargo build --release --package bitig-core)

LOCAL_LIB="${HOME}/.local/lib/bitig"
LOCAL_BIN="${HOME}/.local/bin"
LOCAL_ICON="${HOME}/.local/share/icons/hicolor/scalable/apps"

install -d -m 0755 "${LOCAL_LIB}" "${LOCAL_BIN}" "${LOCAL_ICON}"
install -m 0644 "${ROOT_DIR}/target/release/libbitig_core.so" "${LOCAL_LIB}/libbitig_core.so"
install -m 0755 "${ROOT_DIR}/linux/ibus/ibus-engine-bitig" "${LOCAL_BIN}/ibus-engine-bitig"
install -m 0644 "${ROOT_DIR}/linux/ibus/icons/bitig.svg" "${LOCAL_ICON}/bitig.svg"

cat <<EOF

[OK] Bitig yerel kullanıcı dizinine kuruldu (~/.local):
  - Kütüphane : ${LOCAL_LIB}/libbitig_core.so
  - Motor     : ${LOCAL_BIN}/ibus-engine-bitig
  - İkon      : ${LOCAL_ICON}/bitig.svg

Sistem genelinde GNOME/XFCE Ayarlar → Klavye listesinde "Türkçe (Bitig)" olarak
görünmesi için .deb paketini kurmanız önerilir:

  bash linux/packaging/build-deb.sh
  sudo apt install ./dist/bitig_0.2.0_amd64.deb
  ibus restart

Geliştirici testi için doğrudan çalıştırma:
  python3 "${ROOT_DIR}/linux/ibus/test_ibus_bridge.py"
  "${LOCAL_BIN}/ibus-engine-bitig"
EOF
