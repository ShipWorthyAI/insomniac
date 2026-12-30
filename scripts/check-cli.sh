#!/usr/bin/env bash
# Checks the built insomniac command: its version, a dry run, a session that moves the cursor and is
# stopped with a signal, one whose log nobody reads, its status, and errors.
#
# Needs a graphical login session, and that nobody touches the mouse. The command gets a temporary
# home, so your settings and counts stay as they are.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd -P)"
program="$repo_root/target/release/insomniac"

fail() {
	echo "$1" >&2
	exit 1
}

architectures="$(lipo -archs "$program")"
[[ "$architectures" == "arm64" ]] || fail "Expected an arm64 executable, got: $architectures"

minimum="$(plutil -extract LSMinimumSystemVersion raw "$repo_root/apps/menubar/Info.plist")"
vtool -show-build "$program" | grep -qw "minos $minimum" || fail "Expected an executable for macOS $minimum"

version="insomniac $("$repo_root/scripts/version.sh" current)"
[[ "$("$program" --version)" == "$version" ]] || fail "Expected --version to print: $version"

home="$(mktemp -d)"
export HOME="$home"
cleanup() {
	jobs -p | xargs kill 2>/dev/null || true
	wait
	rm -rf "$home"
}
trap cleanup EXIT

expect() {
	local text="$1" file="$2"
	grep -qF -- "$text" "$file" && return
	echo "Expected \"$text\" in:" >&2
	cat "$file" >&2
	exit 1
}

wait_for() {
	local text="$1" file="$2"
	for _ in $(seq 1 30); do
		grep -qF -- "$text" "$file" && return
		sleep 0.5
	done
	expect "$text" "$file"
}

# Where a dry run says the cursor is, as "x y".
cursor() {
	"$program" --once --dry-run --verbose 2>"$home/dry-run"
	expect "INFO Dry run: would blink cursor by (" "$home/dry-run"
	sed -nE 's/^DEBUG Cursor from \(([^,]+),([^)]+)\).*/\1 \2/p' "$home/dry-run"
}

before="$(cursor)"
[[ -n "$before" ]] || fail "The dry run doesn't say where the cursor is"

"$program" --interval 5 --verbose 2>"$home/session" &
pid=$!
wait_for "INFO Blinked cursor by (" "$home/session"
sleep 1
"$program" --status >"$home/status"
for line in "running: true" "interval_minutes: 5" "next_blink_in: 4:5" "total_blinks: 1" "sessions: 2"; do
	expect "$line" "$home/status"
done

started=$SECONDS
kill -TERM "$pid"
wait "$pid"
((SECONDS - started < 5)) || fail "The session took too long to stop"
expect "INFO Shutting down." "$home/session"
"$program" --status >"$home/status"
expect "running: false" "$home/status"

# Nobody reads the log any more once `head` has its line.
mkfifo "$home/log"
"$program" --dry-run 2>"$home/log" &
pid=$!
head -n 1 "$home/log" >/dev/null
for _ in $(seq 1 30); do
	"$program" --status >"$home/status"
	grep -qF "running: true" "$home/status" && break
	sleep 0.5
done
expect "running: true" "$home/status"
kill -TERM "$pid"
wait "$pid" || fail "The session didn't stop cleanly after its log's reader went away"

# A blink moves the cursor by at least a pixel each way, and has to put it back.
after="$(cursor)"
if ! awk -v a="$before" -v b="$after" 'BEGIN {
	split(a, p); split(b, q); dx = p[1] - q[1]; dy = p[2] - q[2]
	exit !(dx * dx < 1 && dy * dy < 1)
}'; then
	fail "The cursor was at $before before the session, and at $after after it"
fi

if "$program" --config "$home/missing.json" 2>"$home/error"; then
	fail "Expected a missing config file to be an error"
fi
expect "Error: Io" "$home/error"

echo "The command blinked the cursor at $before, showed its status and stopped when asked."
