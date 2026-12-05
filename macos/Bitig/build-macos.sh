#!/usr/bin/env bash
set -euo pipefail

# Bitig — Universal macOS (arm64 + x86_64) InputMethodKit .app bundle builder
# Must be executed on macOS with Xcode Command Line Tools + Rust targets:
#   rustup target add aarch64-apple-darwin x86_64-apple-darwin

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT_DIR="$(cd "${SCRIPT_DIR}/../.." && pwd)"
OUT_DIR="${ROOT_DIR}/dist"
APP_DIR="${OUT_DIR}/Bitig.app"
BUILD_TMP="$(mktemp -d "${TMPDIR:-/tmp}/bitig-macos.XXXXXX")"
trap 'rm -rf "${BUILD_TMP}"' EXIT

if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "ERROR: build-macos.sh must run on macOS (Darwin)." >&2
    exit 1
fi

echo "==> [1/4] Building Rust staticlib (bitig-core) for arm64 and x86_64..."
(
    cd "${ROOT_DIR}"
    cargo build --release --package bitig-core --target aarch64-apple-darwin
    cargo build --release --package bitig-core --target x86_64-apple-darwin
)

LIB_ARM64="${ROOT_DIR}/target/aarch64-apple-darwin/release/libbitig_core.a"
LIB_X86="${ROOT_DIR}/target/x86_64-apple-darwin/release/libbitig_core.a"
HEADER="${ROOT_DIR}/core/include/bitig.h"
SWIFT_SRCS=("${SCRIPT_DIR}/main.swift" "${SCRIPT_DIR}/BitigController.swift")

echo "==> [2/4] Compiling Swift InputMethodKit binaries (arm64 + x86_64)..."
SDK_PATH="$(xcrun --sdk macosx --show-sdk-path)"

swiftc -O \
    -target arm64-apple-macos12.0 \
    -sdk "${SDK_PATH}" \
    -import-objc-header "${HEADER}" \
    "${SWIFT_SRCS[@]}" \
    "${LIB_ARM64}" \
    -framework Cocoa \
    -framework InputMethodKit \
    -o "${BUILD_TMP}/Bitig-arm64"

swiftc -O \
    -target x86_64-apple-macos12.0 \
    -sdk "${SDK_PATH}" \
    -import-objc-header "${HEADER}" \
    "${SWIFT_SRCS[@]}" \
    "${LIB_X86}" \
    -framework Cocoa \
    -framework InputMethodKit \
    -o "${BUILD_TMP}/Bitig-x86_64"

echo "==> [3/4] Creating Universal Bitig.app bundle..."
rm -rf "${APP_DIR}"
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

lipo -create \
    "${BUILD_TMP}/Bitig-arm64" \
    "${BUILD_TMP}/Bitig-x86_64" \
    -output "${APP_DIR}/Contents/MacOS/Bitig"
chmod 0755 "${APP_DIR}/Contents/MacOS/Bitig"

cp "${SCRIPT_DIR}/Info.plist" "${APP_DIR}/Contents/Info.plist"
cp "${ROOT_DIR}/linux/ibus/icons/bitig.svg" "${APP_DIR}/Contents/Resources/bitig.svg"

echo "==> [4/4] Verifying Universal Mach-O architectures..."
lipo -info "${APP_DIR}/Contents/MacOS/Bitig"
echo "[OK] Built ${APP_DIR}"
