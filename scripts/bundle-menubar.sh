#!/usr/bin/env bash
# Packages target/release/insomniac-menubar as Insomniac.app and, unless told not to, a DMG.
#
# Environment, all optional:
#   APPLE_SIGNING_IDENTITY   Developer ID identity. Without it the app is signed ad hoc, which only
#                            this Mac accepts.
#   APPLE_API_KEY, APPLE_API_ISSUER, APPLE_API_KEY_PATH
#                            App Store Connect key. With all three, and an identity, the app is
#                            notarized and stapled before it goes into the DMG.
set -euo pipefail

usage() {
	echo "Usage: scripts/bundle-menubar.sh [--app-only]" >&2
	exit 2
}

make_dmg=true
case "$#:${1:-}" in
0:) ;;
1:--app-only) make_dmg=false ;;
*) usage ;;
esac

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
menubar="$repo_root/apps/menubar"
release="$repo_root/target/release"
app="$release/bundle/macos/Insomniac.app"
version="$("$repo_root/scripts/version.sh" current)"
dmg="$release/bundle/dmg/Insomniac_${version}_aarch64.dmg"
identity="${APPLE_SIGNING_IDENTITY:-}"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

assemble_app() {
	rm -rf "$app"
	mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
	cp "$release/insomniac-menubar" "$app/Contents/MacOS/"
	cp "$menubar"/icons/* "$app/Contents/Resources/"
	cp "$menubar/Info.plist" "$app/Contents/"
	plutil -insert CFBundleShortVersionString -string "$version" "$app/Contents/Info.plist"
	plutil -insert CFBundleVersion -string "$version" "$app/Contents/Info.plist"
	# codesign refuses files with Finder attributes.
	xattr -cr "$app"
}

# The executable is the only code in the bundle, and signing the bundle signs it too.
sign_app() {
	if [[ -z "$identity" ]]; then
		echo "APPLE_SIGNING_IDENTITY is not set: signing the app ad hoc"
		codesign --force --sign - "$app"
		return
	fi
	codesign --force --options runtime --timestamp --sign "$identity" "$app"
}

notarize_app() {
	if [[ -z "$identity" || -z "${APPLE_API_KEY:-}" || -z "${APPLE_API_ISSUER:-}" || -z "${APPLE_API_KEY_PATH:-}" ]]; then
		echo "No signing identity or App Store Connect key: not notarizing the app"
		return
	fi
	ditto -c -k --keepParent "$app" "$work/Insomniac.zip"
	xcrun notarytool submit "$work/Insomniac.zip" \
		--key "$APPLE_API_KEY_PATH" \
		--key-id "$APPLE_API_KEY" \
		--issuer "$APPLE_API_ISSUER" \
		--wait
	# Fails if Apple rejected the app: there is no ticket to staple.
	xcrun stapler staple "$app"
}

build_dmg() {
	mkdir -p "$work/dmg" "$(dirname "$dmg")"
	ditto "$app" "$work/dmg/Insomniac.app"
	ln -s /Applications "$work/dmg/Applications"
	# On CI runners, hdiutil can find its own scratch volume busy.
	local attempt
	for attempt in 1 2 3; do
		if hdiutil create -volname Insomniac -srcfolder "$work/dmg" -fs HFS+ -format UDZO -ov "$dmg"; then
			break
		elif [[ "$attempt" -eq 3 ]]; then
			return 1
		fi
		sleep 5
	done
	if [[ -n "$identity" ]]; then
		codesign --force --timestamp --sign "$identity" "$dmg"
	fi
}

assemble_app
sign_app
notarize_app
echo "Built $app"
if [[ "$make_dmg" == true ]]; then
	build_dmg
	echo "Built $dmg"
fi
