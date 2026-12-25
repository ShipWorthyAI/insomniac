#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cargo_toml="$repo_root/Cargo.toml"
package_blood="$repo_root/apps/menubar/package.blood"

usage() {
	cat <<'USAGE'
Usage: scripts/version.sh <current|check|set VERSION>

Commands:
  current       Print the Cargo workspace package version.
  check         Fail unless Cargo and Blood versions match.
  set VERSION   Set Cargo and Blood versions, then refresh Cargo.lock.
USAGE
}

read_versions() {
	python3 - "$cargo_toml" "$package_blood" <<'PY'
import re
import sys
import tomllib
from pathlib import Path

cargo_toml = Path(sys.argv[1])
package_blood = Path(sys.argv[2])

cargo = tomllib.loads(cargo_toml.read_text())
blood = re.search(r'^    version: "([^"]*)"$', package_blood.read_text(), re.MULTILINE)
if blood is None:
    raise SystemExit(f"failed to find version in {package_blood}")

print(cargo["workspace"]["package"]["version"])
print(blood[1])
PY
}

set_versions() {
	local version="$1"
	python3 - "$cargo_toml" "$package_blood" "$version" <<'PY'
import re
import sys
from pathlib import Path

cargo_toml = Path(sys.argv[1])
package_blood = Path(sys.argv[2])
version = sys.argv[3]

if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:[-+][0-9A-Za-z.-]+)?", version):
    raise SystemExit(f"invalid version: {version}")

lines = cargo_toml.read_text().splitlines(keepends=True)
in_workspace_package = False
updated = False

for index, line in enumerate(lines):
    stripped = line.strip()
    if stripped.startswith("[") and stripped.endswith("]"):
        in_workspace_package = stripped == "[workspace.package]"
        continue
    if in_workspace_package and stripped.startswith("version"):
        newline = "\n" if line.endswith("\n") else ""
        lines[index] = f'version = "{version}"{newline}'
        updated = True
        break

if not updated:
    raise SystemExit("failed to find [workspace.package] version in Cargo.toml")

blood, replaced = re.subn(
    r'^    version: "[^"]*"$',
    f'    version: "{version}"',
    package_blood.read_text(),
    count=1,
    flags=re.MULTILINE,
)
if replaced == 0:
    raise SystemExit(f"failed to find version in {package_blood}")

cargo_toml.write_text("".join(lines))
package_blood.write_text(blood)
PY
}

refresh_lockfile() {
	if command -v mise >/dev/null 2>&1; then
		(cd "$repo_root" && mise exec -- cargo update --workspace --offline >/dev/null)
	else
		(cd "$repo_root" && cargo update --workspace --offline >/dev/null)
	fi
}

command="${1:-}"
case "$command" in
current)
	read_versions | sed -n '1p'
	;;
check)
	versions="$(read_versions)"
	cargo_version="$(printf '%s\n' "$versions" | sed -n '1p')"
	blood_version="$(printf '%s\n' "$versions" | sed -n '2p')"
	if [[ "$cargo_version" != "$blood_version" ]]; then
		echo "Version mismatch: Cargo.toml=$cargo_version apps/menubar/package.blood=$blood_version" >&2
		exit 1
	fi
	echo "Version check passed: $cargo_version"
	;;
set)
	if [[ $# -ne 2 ]]; then
		usage >&2
		exit 2
	fi
	set_versions "$2"
	refresh_lockfile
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
