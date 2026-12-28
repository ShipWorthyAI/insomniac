#!/usr/bin/env bash
# TEMPORARY, removed before this branch merges. Shows what a crash message does to a session.
set -uo pipefail
out="$PWD/evidence"
mkdir -p "$out"
support="$HOME/Library/Application Support/insomniac"
log="$HOME/Library/Logs/ai.shipworthy.insomniac/Insomniac.log"

cat >/tmp/probe.c <<'C'
#include <ApplicationServices/ApplicationServices.h>
#include <stdio.h>
int main(void) {
    CGEventRef e = CGEventCreate(NULL);
    if (!e) { puts("CGEventCreate: NULL"); return 0; }
    CGPoint p = CGEventGetLocation(e);
    printf("cursor %.0f,%.0f move=%d post_access=%d\n", p.x, p.y,
           CGDisplayMoveCursorToPoint(CGMainDisplayID(), p), CGPreflightPostEventAccess());
}
C
clang -framework ApplicationServices -o /tmp/probe /tmp/probe.c

cat >/tmp/click.c <<'C'
#include <ApplicationServices/ApplicationServices.h>
#include <stdlib.h>
#include <unistd.h>
int main(int argc, char **argv) {
    CGPoint p = CGPointMake(atof(argv[1]), atof(argv[2]));
    CGEventPost(kCGHIDEventTap, CGEventCreateMouseEvent(NULL, kCGEventMouseMoved, p, 0));
    usleep(300000);
    CGEventPost(kCGHIDEventTap, CGEventCreateMouseEvent(NULL, kCGEventLeftMouseDown, p, 0));
    usleep(100000);
    CGEventPost(kCGHIDEventTap, CGEventCreateMouseEvent(NULL, kCGEventLeftMouseUp, p, 0));
}
C
clang -framework ApplicationServices -o /tmp/click /tmp/click.c

open_menu() {
	/tmp/click 773 15
	sleep 2
	screencapture -x "$out/$1.png"
	/tmp/click 100 600
}
state() {
	echo "--- $1 $(date +%T)"
	echo "front: $(lsappinfo info -only name "$(lsappinfo front)")"
	echo "probe: $(/tmp/probe)"
	pmset -g assertions | grep -i insomniac || echo "no Insomniac assertion"
	tail -n 4 "$log"
}

sw_vers
defaults write com.apple.CrashReporter DialogType prompt
for side in before after; do
	echo "=== $side"
	rm -f "$log"
	mkdir -p "$support" "$HOME/Library/LaunchAgents"
	echo '{"interval": 1, "allow_display_sleep": false}' >"$support/config.json"
	touch "$HOME/Library/LaunchAgents/Insomniac.plist"
	# Launched by macOS and not by this shell, so that it has only its own permissions.
	open -n "/tmp/$side/Insomniac.app" --args --started-at-login
	sleep 8
	state "running"
	open -a Calculator
	sleep 5
	killall -SEGV Calculator
	sleep 6
	state "crash message in front"
	screencapture -x "$out/$side-message.png"
	sleep 68
	state "after the next blink was due"
	open_menu "$side-menu"
	if [[ "$side" == after ]]; then
		killall UserNotificationCenter
		sleep 66
		state "message gone"
		open_menu "$side-recovered"
	fi
	cp "$log" "$out/$side.log"
	log show --last 3m --style compact --predicate 'process == "tccd" AND eventMessage CONTAINS "insomniac"' | tail -n 30 >"$out/$side-tcc.log"
	killall insomniac-menubar UserNotificationCenter
	sleep 3
done
