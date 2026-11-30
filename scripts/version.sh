#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
cargo_toml="$repo_root/Cargo.toml"
tauri_conf="$repo_root/apps/menubar/src-tauri/tauri.conf.json"

usage() {
  cat <<'USAGE'
Usage: scripts/version.sh <current|check|set VERSION>

Commands:
  current       Print the Cargo workspace package version.
  check         Fail unless Cargo and Tauri versions match.
  set VERSION   Set Cargo and Tauri versions, then refresh Cargo.lock.
USAGE
}

read_versions() {
  python3 - "$cargo_toml" "$tauri_conf" <<'PY'
import json
import sys
import tomllib
from pathlib import Path

cargo_toml = Path(sys.argv[1])
tauri_conf = Path(sys.argv[2])

cargo = tomllib.loads(cargo_toml.read_text())
tauri = json.loads(tauri_conf.read_text())

print(cargo["workspace"]["package"]["version"])
print(tauri["version"])
PY
}

set_versions() {
  local version="$1"
  python3 - "$cargo_toml" "$tauri_conf" "$version" <<'PY'
import json
import re
import sys
from pathlib import Path

cargo_toml = Path(sys.argv[1])
tauri_conf = Path(sys.argv[2])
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

cargo_toml.write_text("".join(lines))

tauri = json.loads(tauri_conf.read_text())
tauri["version"] = version
tauri_conf.write_text(json.dumps(tauri, indent=2) + "\n")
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
    tauri_version="$(printf '%s\n' "$versions" | sed -n '2p')"
    if [[ "$cargo_version" != "$tauri_version" ]]; then
      echo "Version mismatch: Cargo.toml=$cargo_version apps/menubar/src-tauri/tauri.conf.json=$tauri_version" >&2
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
  -h|--help|help)
    usage
    ;;
  *)
    usage >&2
    exit 2
    ;;
esac
