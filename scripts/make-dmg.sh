#!/bin/bash
# Builds "TailRemote Viewer.app", packages it as a signed and notarized DMG, and
# prepares the release: checksums, release notes and a git tag.
#
#   scripts/make-dmg.sh
#   ALLOW_SAME_VERSION=1 scripts/make-dmg.sh   # rebuild a version that is already tagged
#   ALLOW_DIRTY=1 scripts/make-dmg.sh          # build with uncommitted changes (not for a real release)
#   NO_TAG=1 scripts/make-dmg.sh               # do not create the git tag
#
# Nothing is pushed or published: the script ends by printing the commands for that
# (git push, opening the release page, and copying the title and the notes).
# The app is distributed under AGPL-3.0, so a release is always built from a commit and
# tagged: that tag is the corresponding source of the binary.
set -euo pipefail

usage() {
  cat <<'USAGE'
Usage: scripts/make-dmg.sh

Builds the app, signs and notarizes it, and prepares a release in dist/: the DMG,
SHA256SUMS.txt, release notes, and a git tag v<version>. Nothing is pushed or published;
the commands for that are printed at the end.

The version comes from Packaging/Info.plist (CFBundleShortVersionString, with
CFBundleVersion as the build number) and must be newer than the last release.
Everything must be committed first.

Options are environment variables:
  NOTARY_PROFILE=<name>   notarytool keychain profile to use (found automatically if stored)
  SIGN_IDENTITY=<name>    "Developer ID Application: ..." certificate (found automatically)
  ALLOW_SAME_VERSION=1    rebuild a version that is already tagged, from its commit
  ALLOW_DIRTY=1           trial build with uncommitted changes; never tagged
  NO_TAG=1                do not create the git tag
USAGE
}

case "${1:-}" in
  "") ;;
  -h|--help|help) usage; exit 0 ;;
  *) echo "error: unknown argument: $1" >&2; usage >&2; exit 2 ;;
esac

cd "$(dirname "$0")/.."

PLIST=Packaging/Info.plist
DIST=dist
TAG_PREFIX=v
REPO_URL=https://github.com/raculus/tailremote-viewer
APP_NAME="TailRemote Viewer"

fail() { echo "error: $*" >&2; exit 1; }

# ---- 1. Checks, before anything slow ----
[[ "$(uname -s)" == "Darwin" ]] || fail "this script builds the macOS app and must run on a Mac"
git rev-parse --is-inside-work-tree >/dev/null 2>&1 || fail "not inside a git repository"
[[ ! -e "$(git rev-parse --git-dir)/MERGE_HEAD" ]] || fail "a merge is in progress; finish it first"

if [[ "${ALLOW_DIRTY:-0}" != "1" ]] && [[ -n "$(git status --porcelain)" ]]; then
  git status --short >&2
  fail "there are uncommitted changes. A release must match a commit, so commit them first (or set ALLOW_DIRTY=1 for a trial build)"
fi

VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$PLIST")"
BUILD="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleVersion' "$PLIST")"
[[ "$VERSION" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || fail "the version in $PLIST must look like 1.2.3 (got: $VERSION)"
[[ "$BUILD" =~ ^[0-9]+$ ]] || fail "CFBundleVersion in $PLIST must be a whole number (got: $BUILD)"

TAG="$TAG_PREFIX$VERSION"
COMMIT="$(git rev-parse HEAD)"
ARCH="${ARCH:-$(uname -m)}"

git fetch --quiet --tags origin 2>/dev/null || echo "note: could not fetch tags from origin; checking local tags only"
RELEASED="$(git tag --list "$TAG_PREFIX[0-9]*" | sed "s/^$TAG_PREFIX//" | sort -V | tail -n 1)"
TAG_EXISTS=0
if git rev-parse -q --verify "refs/tags/$TAG" >/dev/null; then TAG_EXISTS=1; fi

if [[ "${ALLOW_SAME_VERSION:-0}" != "1" ]]; then
  [[ "$TAG_EXISTS" == "0" ]] ||
    fail "$VERSION is already released (tag $TAG). Raise the version in $PLIST (or set ALLOW_SAME_VERSION=1)"
  if [[ -n "$RELEASED" ]]; then
    NEWEST="$(printf '%s\n%s\n' "$RELEASED" "$VERSION" | sort -V | tail -n 1)"
    [[ "$NEWEST" == "$VERSION" ]] || fail "$VERSION is older than the released $RELEASED"
  fi
elif [[ "$TAG_EXISTS" == "1" ]] && [[ "$(git rev-parse "$TAG^{commit}")" != "$COMMIT" ]]; then
  fail "tag $TAG points at another commit; a rebuilt release must come from the tagged commit"
fi
echo "Releasing $VERSION (build $BUILD) from commit ${COMMIT:0:7}; the last release was ${RELEASED:-none}"

# ---- 2. Signing ----
source scripts/ensure-signing.sh
echo "Signing with: $SIGN_IDENTITY"
echo "Notarizing with the profile: $NOTARY_PROFILE"

# ---- 3. Tests ----
if command -v node >/dev/null 2>&1; then
  node --test Tests/StreamMonitor.test.mjs
else
  echo "note: node is not installed; skipping Tests/StreamMonitor.test.mjs"
fi

# ---- 4. Build and sign the app ----
ARCH="$ARCH" RELEASE=1 INSTALL=0 SIGN_IDENTITY="$SIGN_IDENTITY" ./build.sh
APP=".build/$APP_NAME.app"
[[ -d "$APP" ]] || fail "the app was not built: $APP"

BUILT_VERSION="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$APP/Contents/Info.plist")"
[[ "$BUILT_VERSION" == "$VERSION" ]] || fail "the built app is $BUILT_VERSION, expected $VERSION"
[[ -s "$APP/Contents/Resources/LICENSE" ]] ||
  fail "LICENSE is missing from the app bundle; every copy must carry its license"
META="$(codesign -dv --verbose=2 "$APP" 2>&1)"
grep -q '^Authority=Developer ID Application:' <<<"$META" || fail "the app is not signed with a Developer ID certificate"
grep -q '^Timestamp=' <<<"$META" || fail "the app's signature has no secure timestamp"
grep -Eq '^CodeDirectory .*\(runtime\)' <<<"$META" || fail "the app is not signed with the hardened runtime"

# ---- 5. DMG, notarization ----
mkdir -p "$DIST"
DMG="$DIST/TailRemoteViewer-$VERSION-$ARCH.dmg"
STAGE="$(mktemp -d)"
cp -R "$APP" "$STAGE/"
ln -s /Applications "$STAGE/Applications"
rm -f "$DMG"
hdiutil create -volname "$APP_NAME" -srcfolder "$STAGE" -ov -format UDZO "$DMG" >/dev/null
rm -rf "$STAGE"

codesign --force --timestamp --sign "$SIGN_IDENTITY" "$DMG"
echo "Submitting $DMG for Apple notarization (profile: $NOTARY_PROFILE)..."
xcrun notarytool submit "$DMG" --keychain-profile "$NOTARY_PROFILE" --wait
xcrun stapler staple "$DMG"
xcrun stapler staple "$APP"
spctl --assess --type open --context context:primary-signature --verbose "$DMG"
spctl --assess --type execute --verbose "$APP"

# A release build must be the one this commit describes.
if [[ "${ALLOW_DIRTY:-0}" != "1" ]] && [[ -n "$(git status --porcelain)" ]]; then
  git status --short >&2
  fail "the build changed tracked files; the release would not match commit ${COMMIT:0:7}"
fi

# ---- 6. Checksums and release notes ----
SUMS="$DIST/SHA256SUMS.txt"
printf '%s  %s\n' "$(shasum -a 256 "$DMG" | cut -d ' ' -f 1)" "$(basename "$DMG")" > "$SUMS.tmp"
mv -f "$SUMS.tmp" "$SUMS"

NOTES="$DIST/RELEASE_NOTES-$VERSION.md"
cat > "$NOTES" <<NOTES_EOF
# TailRemote Viewer $VERSION

A macOS app that opens a [CokacRemote](https://github.com/kstost/cokactail) host's web
viewer in its own window and sends every key, including system shortcuts such as
Command-Tab and Command-Space, to the remote desktop.

## Install

1. Open \`$(basename "$DMG")\` and drag TailRemote Viewer to Applications.
2. Start it and allow Accessibility when asked (System Settings, Privacy & Security).
   The app connects once it is allowed; it needs the permission to send every key to the host.
3. Enter the host's address, for example \`device.your-tailnet.ts.net\`, then the host's
   remote password.

Requires macOS 13 or later ($ARCH), Tailscale, and a CokacRemote host to connect to.
The app is signed with a Developer ID certificate and notarized by Apple.

## Checksums (SHA-256)

\`\`\`
$(cat "$SUMS")
\`\`\`

## Source code

This release was built from tag [\`$TAG\`]($REPO_URL/tree/$TAG) (commit \`$COMMIT\`).
That tag is the complete corresponding source of this binary, under the GNU Affero
General Public License v3.0. The license is also inside the app, in
\`TailRemote Viewer.app/Contents/Resources\`.
NOTES_EOF

# ---- 7. Tag ----
if [[ "${NO_TAG:-0}" == "1" ]]; then
  echo "Not tagging (NO_TAG=1)."
elif [[ "${ALLOW_DIRTY:-0}" == "1" ]] && [[ -n "$(git status --porcelain)" ]]; then
  echo "Not tagging: the working tree has uncommitted changes, so this is a trial build."
elif [[ "$TAG_EXISTS" == "1" ]]; then
  echo "Tag $TAG already exists on this commit."
else
  git var GIT_COMMITTER_IDENT >/dev/null 2>&1 ||
    fail "git does not know who you are. Set user.name and user.email, then run: git tag -a $TAG -m \"TailRemote Viewer $VERSION\""
  git tag -a "$TAG" -m "TailRemote Viewer $VERSION"
  echo "Tagged ${COMMIT:0:7} as $TAG"
fi

echo
echo "Release $VERSION is ready in $DIST:"
for asset in "$DMG" "$SUMS" "$NOTES"; do
  printf '  %s (%s bytes)\n' "$asset" "$(stat -f %z "$asset")"
done
echo
TITLE="$APP_NAME $VERSION"
echo "Nothing has been pushed or published. Next, from this folder:"
echo
echo "1. Push the commit and the tag:"
echo "     git push origin HEAD $TAG"
echo
echo "2. Open the page for the new release:"
echo "     open \"$REPO_URL/releases/new?tag=$TAG\""
echo
echo "3. Release title: $TITLE"
echo "   Copy it to the clipboard:"
echo "     printf '%s' \"$TITLE\" | pbcopy"
echo
echo "4. Release notes. Copy them to the clipboard:"
echo "     pbcopy < \"$NOTES\""
echo
echo "5. Attach these two files (this shows them in Finder):"
echo "     open -R \"$DMG\" \"$SUMS\""
if command -v gh >/dev/null 2>&1; then
  echo
  echo "Or, instead of steps 2 to 5:"
  echo "     gh release create $TAG --repo raculus/tailremote-viewer --title \"$TITLE\" --notes-file \"$NOTES\" \"$DMG\" \"$SUMS\""
fi
