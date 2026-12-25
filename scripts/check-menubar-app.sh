#!/usr/bin/env bash
# Checks the built Insomniac.app: its bundle and DMG, and that it launches, starts a session, keeps
# the Mac awake and turns away a second copy.
#
# Needs a graphical login session with no other copy of Insomniac running. The app gets a temporary
# home, so your settings stay as they are, but the session blinks the real cursor once.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd -P)"
app="$repo_root/target/release/bundle/macos/Insomniac.app"
program="$app/Contents/MacOS/insomniac-menubar"

plutil -lint "$app/Contents/Info.plist"
codesign --verify --deep --strict --verbose=2 "$app"
architectures="$(lipo -archs "$program")"
if [[ "$architectures" != "arm64" ]]; then
	echo "Expected an arm64 executable, got: $architectures" >&2
	exit 1
fi

minimum="$(plutil -extract LSMinimumSystemVersion raw "$app/Contents/Info.plist")"
if ! vtool -show-build "$program" | grep -qw "minos $minimum"; then
	echo "Expected an executable for macOS $minimum, as Info.plist says:" >&2
	vtool -show-build "$program" >&2
	exit 1
fi

version="$("$repo_root/scripts/version.sh" current)"
dmg="$repo_root/target/release/bundle/dmg/Insomniac_${version}_aarch64.dmg"
# `mise run menubar-app` doesn't make one.
if [[ -f "$dmg" ]]; then
	hdiutil verify "$dmg"
fi

home="$(mktemp -d)"
log="$home/Library/Logs/ai.shipworthy.insomniac/Insomniac.log"
metrics="$home/Library/Application Support/insomniac/metrics.json"
agent="$home/Library/LaunchAgents/Insomniac.plist"
cleanup() {
	jobs -p | xargs kill 2>/dev/null || true
	wait
	rm -rf "$home"
}
trap cleanup EXIT

wait_for() {
	local text="$1" file="$2"
	for _ in $(seq 1 30); do
		if grep -qF -- "$text" "$file" 2>/dev/null; then
			return
		fi
		sleep 0.5
	done
	echo "No \"$text\" in $file after 15 seconds." >&2
	show_logs
	exit 1
}

show_logs() {
	echo "The app printed:" >&2
	cat "$home/output" >&2
	echo "The app logged:" >&2
	cat "$log" >&2 || true
}

# Asks macOS, not the app, whether the app is keeping the Mac awake.
wait_for_assertion() {
	local assertions
	for _ in $(seq 1 30); do
		assertions="$(pmset -g assertions)"
		if grep -F "pid $pid(" <<<"$assertions" |
			grep -qF 'PreventUserIdleSystemSleep named: "Insomniac Active"'; then
			return
		fi
		sleep 0.5
	done
	echo "macOS lists no keep-awake assertion for the app after 15 seconds:" >&2
	echo "$assertions" >&2
	show_logs
	exit 1
}

# An agent from an older copy, which a login launch must take over.
mkdir -p "$(dirname "$agent")"
echo "an older registration" >"$agent"

HOME="$home" "$program" --started-at-login >"$home/output" 2>&1 &
pid=$!
wait_for "Registered for system sleep/wake power notifications" "$log"
wait_for '"session_count": 1' "$metrics"
wait_for '"total_blinks": 1' "$metrics"
wait_for "<string>$program</string><string>--started-at-login</string>" "$agent"
plutil -lint "$agent"
wait_for_assertion

HOME="$home" "$program" >>"$home/output" 2>&1 &
second_pid=$!
wait_for "Insomniac is already running; ignoring second launch" "$log"
wait "$second_pid"
kill -0 "$pid"
echo "The app launched, started a session, blinked, kept the Mac awake and refused a second copy."
