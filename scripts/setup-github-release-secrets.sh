#!/usr/bin/env bash
set -euo pipefail

repo="${GITHUB_REPOSITORY:-ShipWorthyAI/insomniac}"
environment="${GITHUB_ENVIRONMENT:-}"
repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
default_p12_path="${P12_PATH:-$repo_root/certificates/Certificates.p12}"
default_signing_identity="${APPLE_SIGNING_IDENTITY:-}"
default_team_id="${APPLE_TEAM_ID:-}"

usage() {
  cat <<'USAGE'
Usage: scripts/setup-github-release-secrets.sh [--repo OWNER/REPO] [--env ENVIRONMENT]

Prompts for the local Apple and GitHub values needed by .github/workflows/release.yml,
then uploads them as GitHub Actions secrets with `gh secret set`.

Options:
  --repo OWNER/REPO   Target GitHub repository (default: $GITHUB_REPOSITORY or ShipWorthyAI/insomniac)
  --env ENVIRONMENT   Target GitHub Actions environment (e.g. release; default: $GITHUB_ENVIRONMENT or repository level)
  -h, --help          Show this help message

Optional environment variable defaults:
  P12_PATH                                 Developer ID .p12 path (default: certificates/Certificates.p12)
  APPLE_SIGNING_IDENTITY                   Apple Developer ID Application signing identity
  APPLE_TEAM_ID                            Apple Developer Team ID
  APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD  Password for the .p12 archive
  ASC_KEY_PATH                             App Store Connect API .p8 private key path
  APPLE_API_KEY                            App Store Connect API key ID
  APPLE_API_ISSUER                         App Store Connect API issuer ID
  HOMEBREW_TAP_TOKEN                       GitHub token with workflow dispatch access to ShipWorthyAI/homebrew-tap
USAGE
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --repo)
      if [[ $# -lt 2 || -z "$2" ]]; then
        echo "Missing value for --repo." >&2
        exit 2
      fi
      repo="$2"
      shift 2
      ;;
    --env)
      if [[ $# -lt 2 || -z "$2" ]]; then
        echo "Missing value for --env." >&2
        exit 2
      fi
      environment="$2"
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unexpected argument: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

require_command() {
  if ! command -v "$1" >/dev/null 2>&1; then
    echo "Missing required command: $1" >&2
    exit 1
  fi
}

prompt_default() {
  local prompt="$1"
  local default_value="${2:-}"
  local answer

  if [[ -n "$default_value" ]]; then
    read -r -p "$prompt [$default_value]: " answer
  else
    read -r -p "$prompt: " answer
  fi
  printf '%s' "${answer:-$default_value}"
}

prompt_secret() {
  local prompt="$1"
  local answer

  read -r -s -p "$prompt: " answer
  printf '\n' >&2
  printf '%s' "$answer"
}

require_non_empty_secret() {
  local name="$1"
  local value="$2"

  if [[ -z "$value" ]]; then
    echo "Refusing to set empty secret: $name" >&2
    exit 1
  fi
}

base64_file() {
  base64 < "$1" | tr -d '\n'
}

set_secret() {
  local name="$1"
  local value="$2"
  local -a gh_args=(--repo "$repo")

  if [[ -n "$environment" ]]; then
    gh_args+=(--env "$environment")
  fi

  require_non_empty_secret "$name" "$value"
  printf '%s' "$value" | gh secret set "$name" "${gh_args[@]}"
}

require_command gh
require_command openssl
gh auth status --hostname github.com >/dev/null

p12_path="$(prompt_default "Developer ID .p12 path" "$default_p12_path")"
signing_identity="$(prompt_default "Apple signing identity" "$default_signing_identity")"
require_non_empty_secret APPLE_SIGNING_IDENTITY "$signing_identity"
team_id="$(prompt_default "Apple team ID" "$default_team_id")"
require_non_empty_secret APPLE_TEAM_ID "$team_id"

if [[ ! -f "$p12_path" ]]; then
  echo "p12 file does not exist: $p12_path" >&2
  exit 1
fi

p12_password="${APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD:-}"
if [[ -z "$p12_password" ]]; then
  p12_password="$(prompt_secret "Developer ID .p12 password")"
fi

echo "Verifying p12 password and certificate metadata..."
if ! openssl pkcs12 -in "$p12_path" -nokeys -info -passin "pass:$p12_password" >/dev/null 2>&1; then
  echo "Could not decode $p12_path with the provided password." >&2
  exit 1
fi

if command -v security >/dev/null 2>&1; then
  if ! security find-identity -v -p codesigning 2>/dev/null | grep -Fq "$signing_identity"; then
    {
      echo "Warning: signing identity not found in the local keychain:"
      echo "  $signing_identity"
      echo "The GitHub workflow can still use the p12, but confirm the identity string is exact."
    } >&2
  fi
fi

asc_key_path="$(prompt_default "App Store Connect .p8 key path" "${ASC_KEY_PATH:-}")"
if [[ ! -f "$asc_key_path" ]]; then
  echo "App Store Connect key file does not exist: $asc_key_path" >&2
  exit 1
fi

apple_api_key="$(prompt_default "App Store Connect key ID" "${APPLE_API_KEY:-}")"
apple_api_issuer="$(prompt_default "App Store Connect issuer ID" "${APPLE_API_ISSUER:-}")"
homebrew_tap_token="${HOMEBREW_TAP_TOKEN:-}"
if [[ -z "$homebrew_tap_token" ]]; then
  homebrew_tap_token="$(prompt_secret "GitHub token for ShipWorthyAI/homebrew-tap")"
fi
keychain_password="$(openssl rand -base64 32)"

if [[ -n "$environment" ]]; then
  echo "Setting GitHub Actions secrets on $repo (environment: $environment)..."
else
  echo "Setting GitHub Actions secrets on $repo..."
fi
set_secret APPLE_DEVELOPER_ID_CERTIFICATE_BASE64 "$(base64_file "$p12_path")"
set_secret APPLE_DEVELOPER_ID_CERTIFICATE_PASSWORD "$p12_password"
set_secret APPLE_KEYCHAIN_PASSWORD "$keychain_password"
set_secret APPLE_SIGNING_IDENTITY "$signing_identity"
set_secret APPLE_TEAM_ID "$team_id"
set_secret APPLE_API_ISSUER "$apple_api_issuer"
set_secret APPLE_API_KEY "$apple_api_key"
set_secret APPLE_API_PRIVATE_KEY_BASE64 "$(base64_file "$asc_key_path")"
set_secret HOMEBREW_TAP_TOKEN "$homebrew_tap_token"

if [[ -n "$environment" ]]; then
  echo "Secrets configured. Current secrets for environment '$environment':"
  gh secret list --repo "$repo" --env "$environment" | sort
else
  echo "Secrets configured. Current repository secrets:"
  gh secret list --repo "$repo" | sort
fi
