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
mkdir -p \
    "${APP_DIR}/Contents/MacOS" \
    "${APP_DIR}/Contents/Resources/Base.lproj" \
    "${APP_DIR}/Contents/Resources/en.lproj" \
    "${APP_DIR}/Contents/Resources/tr.lproj"

lipo -create \
    "${BUILD_TMP}/Bitig-arm64" \
    "${BUILD_TMP}/Bitig-x86_64" \
    -output "${APP_DIR}/Contents/MacOS/Bitig"
chmod 0755 "${APP_DIR}/Contents/MacOS/Bitig"

cp "${SCRIPT_DIR}/Info.plist" "${APP_DIR}/Contents/Info.plist"
printf 'APPL????' > "${APP_DIR}/Contents/PkgInfo"

# Generate native 16x16pt (1x + 2x Retina) monochrome template TIFF icon
# matching macOS Input Source badges (rounded rect with carved Bitig tamga).
swift - "${BUILD_TMP}/Bitig.png" "${BUILD_TMP}/Bitig@2x.png" <<'SWIFT'
import Cocoa

let args = CommandLine.arguments
let out1x = args[1]
let out2x = args[2]

func renderBadge(pixels: Int, path: String) {
    let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil,
        pixelsWide: pixels,
        pixelsHigh: pixels,
        bitsPerSample: 8,
        samplesPerPixel: 4,
        hasAlpha: true,
        isPlanar: false,
        colorSpaceName: .deviceRGB,
        bytesPerRow: 0,
        bitsPerPixel: 0
    )!
    rep.size = NSSize(width: 16, height: 16)

    NSGraphicsContext.saveGraphicsState()
    let ctx = NSGraphicsContext(bitmapImageRep: rep)!
    NSGraphicsContext.current = ctx
    let cg = ctx.cgContext

    cg.clear(CGRect(x: 0, y: 0, width: 16, height: 16))
    cg.setShouldAntialias(true)

    // Solid black 16x16pt rounded square badge (macOS tints template images automatically)
    let badgeRect = CGRect(x: 0.0, y: 0.0, width: 16.0, height: 16.0)
    let badgePath = CGPath(roundedRect: badgeRect, cornerWidth: 3.2, cornerHeight: 3.2, transform: nil)
    cg.setFillColor(NSColor.black.cgColor)
    cg.addPath(badgePath)
    cg.fillPath()

    // Carve out the Bitig tamga silhouette (normalized from bitig.svg 96x96 viewBox)
    cg.saveGState()
    cg.translateBy(x: 0, y: 16)
    cg.scaleBy(x: 1, y: -1)

    let scale: CGFloat = 13.8 / 64.0
    cg.translateBy(x: 8.0 - 48.0 * scale, y: 8.0 - 48.0 * scale)
    cg.scaleBy(x: scale, y: scale)

    cg.setBlendMode(.clear)

    // 1. Top diamond
    let diamond = CGMutablePath()
    diamond.move(to: CGPoint(x: 48, y: 15.5))
    diamond.addLine(to: CGPoint(x: 54.0, y: 21.5))
    diamond.addLine(to: CGPoint(x: 48, y: 27.5))
    diamond.addLine(to: CGPoint(x: 42.0, y: 21.5))
    diamond.closeSubpath()
    cg.addPath(diamond)
    cg.fillPath()

    // 2. Upper crescent/horns
    let horns = CGMutablePath()
    horns.move(to: CGPoint(x: 27.5, y: 22.8))
    horns.addLine(to: CGPoint(x: 34.0, y: 19.5))
    horns.addCurve(to: CGPoint(x: 48, y: 30.8), control1: CGPoint(x: 38.0, y: 27.6), control2: CGPoint(x: 42.8, y: 30.8))
    horns.addCurve(to: CGPoint(x: 62.0, y: 19.5), control1: CGPoint(x: 53.2, y: 30.8), control2: CGPoint(x: 58.0, y: 27.6))
    horns.addLine(to: CGPoint(x: 68.5, y: 22.8))
    horns.addCurve(to: CGPoint(x: 48, y: 38.6), control1: CGPoint(x: 62.8, y: 33.4), control2: CGPoint(x: 56.0, y: 38.6))
    horns.addCurve(to: CGPoint(x: 27.5, y: 22.8), control1: CGPoint(x: 40.0, y: 38.6), control2: CGPoint(x: 33.2, y: 33.4))
    horns.closeSubpath()
    cg.addPath(horns)
    cg.fillPath()

    // 3. Neck + central ring (outer carved, inner dot restored)
    cg.fill(CGRect(x: 43.5, y: 34.5, width: 9.0, height: 8.5))
    cg.fillEllipse(in: CGRect(x: 35.5, y: 38.2, width: 25.0, height: 25.0))

    // 4. Lower legs/base
    let base = CGMutablePath()
    base.move(to: CGPoint(x: 43.5, y: 58.5))
    base.addLine(to: CGPoint(x: 52.5, y: 58.5))
    base.addLine(to: CGPoint(x: 52.5, y: 65.5))
    base.addLine(to: CGPoint(x: 57.0, y: 65.5))
    base.addLine(to: CGPoint(x: 64.5, y: 72.8))
    base.addLine(to: CGPoint(x: 59.0, y: 77.2))
    base.addLine(to: CGPoint(x: 53.0, y: 71.5))
    base.addLine(to: CGPoint(x: 52.5, y: 71.5))
    base.addLine(to: CGPoint(x: 52.5, y: 76.0))
    base.addLine(to: CGPoint(x: 48.0, y: 80.0))
    base.addLine(to: CGPoint(x: 43.5, y: 76.0))
    base.addLine(to: CGPoint(x: 43.5, y: 71.5))
    base.addLine(to: CGPoint(x: 43.0, y: 71.5))
    base.addLine(to: CGPoint(x: 37.0, y: 77.2))
    base.addLine(to: CGPoint(x: 31.5, y: 72.8))
    base.addLine(to: CGPoint(x: 39.0, y: 65.5))
    base.addLine(to: CGPoint(x: 43.5, y: 65.5))
    base.closeSubpath()
    cg.addPath(base)
    cg.fillPath()

    // Restore inner center dot of the ring
    cg.setBlendMode(.normal)
    cg.setFillColor(NSColor.black.cgColor)
    cg.fillEllipse(in: CGRect(x: 42.4, y: 45.1, width: 11.2, height: 11.2))

    cg.restoreGState()
    NSGraphicsContext.restoreGraphicsState()

    let data = rep.representation(using: .png, properties: [:])!
    try! data.write(to: URL(fileURLWithPath: path))
}

renderBadge(pixels: 16, path: out1x)
renderBadge(pixels: 32, path: out2x)
SWIFT

tiffutil -cathidpicheck "${BUILD_TMP}/Bitig.png" "${BUILD_TMP}/Bitig@2x.png" \
    -out "${APP_DIR}/Contents/Resources/Bitig.tiff" >/dev/null

# Localized display names so macOS System Settings & Menu Bar always display "Bitig"
for lang in Base en tr; do
    cat > "${APP_DIR}/Contents/Resources/${lang}.lproj/InfoPlist.strings" <<'EOF'
"CFBundleDisplayName" = "Bitig";
"CFBundleName" = "Bitig";
"org.bitig.inputmethod.Bitig.default" = "Bitig";
EOF
done

# Ad-hoc sign the Universal .app bundle (required on Apple Silicon macOS)
codesign --force --deep --sign - "${APP_DIR}"

echo "==> [4/4] Verifying Universal Mach-O architectures and code signature..."
lipo -info "${APP_DIR}/Contents/MacOS/Bitig"
codesign --verify --deep --strict "${APP_DIR}"
echo "[OK] Built ${APP_DIR}"
