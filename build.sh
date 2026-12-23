#!/bin/bash
# Builds the shared Rust core (`tailremote-core`), links it into "TailRemote Viewer.app",
# signs the bundle, and installs it to /Applications.
#   SIGN_IDENTITY="Developer ID Application: Name (TEAMID)" ./build.sh
#   INSTALL=0 ./build.sh   # build only (.build/TailRemote Viewer.app)
#   RELEASE=1 ./build.sh   # sign with a secure timestamp, as notarization requires
set -euo pipefail
cd "$(dirname "$0")"

: "${SIGN_IDENTITY:?SIGN_IDENTITY를 지정하세요. 예: SIGN_IDENTITY=\"Developer ID Application: Name (TEAMID)\" ./build.sh}"

# Ensure cargo is available when invoked from non-login SSH shells.
if ! command -v cargo >/dev/null 2>&1 && [[ -f "$HOME/.cargo/env" ]]; then
    # shellcheck disable=SC1090
    source "$HOME/.cargo/env"
fi

# Some setups resolve a Command Line Tools SDK that xcodebuild cannot read; use Xcode's.
if ! xcrun --show-sdk-version >/dev/null 2>&1; then
    export SDKROOT="$(xcodebuild -version -sdk macosx Path)"
fi

host_arch="$(uname -m)"
arch="${ARCH:-$host_arch}"
if [[ "$arch" == "$host_arch" ]]; then
    cargo build --release -p tailremote-core
    core_lib_dir="$PWD/target/release"
else
    case "$arch" in
        arm64) rust_target="aarch64-apple-darwin" ;;
        x86_64) rust_target="x86_64-apple-darwin" ;;
        *) echo "Unsupported ARCH=$arch" >&2; exit 1 ;;
    esac
    cargo build --release -p tailremote-core --target "$rust_target"
    core_lib_dir="$PWD/target/$rust_target/release"
fi

swift build -c release --arch "$arch" -Xlinker -L"$core_lib_dir"
bin_dir="$(swift build -c release --arch "$arch" -Xlinker -L"$core_lib_dir" --show-bin-path)"

app=".build/TailRemote Viewer.app"
rm -rf "$app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
cp "$bin_dir/TailRemoteViewer" "$app/Contents/MacOS/TailRemoteViewer"
cp Packaging/Info.plist "$app/Contents/Info.plist"
cp Packaging/TailRemoteViewer.icns "$app/Contents/Resources/"
# Every copy of the app carries its license (AGPL-3.0).
cp LICENSE "$app/Contents/Resources/"

# Everyday builds skip Apple's timestamp server so they work offline. A build that will
# be notarized needs the real timestamp.
if [[ "${RELEASE:-0}" == "1" ]]; then timestamp=--timestamp; else timestamp=--timestamp=none; fi
codesign --force --options runtime "$timestamp" --sign "$SIGN_IDENTITY" "$app"
codesign --verify --deep --strict "$app"
echo "Built $app"

if [[ "${INSTALL:-1}" == "1" ]]; then
    dest="/Applications/TailRemote Viewer.app"
    rm -rf "$dest"
    ditto "$app" "$dest"
    echo "Installed $dest"
fi
