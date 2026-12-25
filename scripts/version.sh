#!/usr/bin/env bash
# Reads, checks and sets Insomniac's version, which the command and the app share.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
# Both contain the version, on a line of its own: what the package is, and what the programs print.
manifest="$repo_root/packages/core/package.blood"
source_file="$repo_root/packages/core/src/insomniac.blood"

usage() {
	cat <<'USAGE'
Usage: scripts/version.sh <current|check|set VERSION>

Commands:
  current       Print the version.
  check         Fail unless the core's package.blood and VERSION have the same version.
  set VERSION   Set both.
USAGE
}

# Prints the version in a file, whose line has only $2 before it.
read_version() {
	local version
	version="$(sed -nE "s/^$2\"([^\"]*)\"\$/\\1/p" "$1")"
	if [[ -z "$version" ]]; then
		echo "No version in $1" >&2
		exit 1
	fi
	echo "$version"
}

write_version() {
	local text
	read_version "$1" "$2" >/dev/null
	text="$(sed -E "s/^($2)\"[^\"]*\"\$/\\1\"$3\"/" "$1")"
	printf '%s\n' "$text" >"$1"
}

in_manifest='    version: '
in_source='pub const VERSION: str = '

command="${1:-}"
case "$command" in
current)
	read_version "$manifest" "$in_manifest"
	;;
check)
	version="$(read_version "$manifest" "$in_manifest")"
	printed="$(read_version "$source_file" "$in_source")"
	if [[ "$version" != "$printed" ]]; then
		echo "Version mismatch: $manifest has $version, and VERSION in $source_file is $printed" >&2
		exit 1
	fi
	echo "Version check passed: $version"
	;;
set)
	if [[ $# -ne 2 ]]; then
		usage >&2
		exit 2
	fi
	if [[ ! "$2" =~ ^[0-9]+\.[0-9]+\.[0-9]+([-+][0-9A-Za-z.-]+)?$ ]]; then
		echo "invalid version: $2" >&2
		exit 1
	fi
	write_version "$manifest" "$in_manifest" "$2"
	write_version "$source_file" "$in_source" "$2"
	"$0" check
	;;
-h | --help | help)
	usage
	;;
*)
	usage >&2
	exit 2
	;;
esac
