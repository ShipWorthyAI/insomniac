# Security Policy

## Supported Versions

Security fixes are provided for the current minor release line:

| Version | Supported |
|---------|-----------|
| `0.1.x` | Yes |
| `< 0.1.0` | No |

## Reporting a Vulnerability

Please report suspected security vulnerabilities **privately** using GitHub Security Advisories:

- **Report privately:** <https://github.com/ShipWorthyAI/insomniac/security/advisories/new>

Please **do not** disclose security vulnerabilities in public GitHub issues, pull requests, or discussions.

### What to include

To help us reproduce and triage the report quickly, please include:

- Affected Insomniac version (`insomniac --version` or release tag)
- Affected component (CLI, menubar app, C shim, or release pipeline)
- macOS version and Apple Silicon model (when relevant)
- Step-by-step reproduction instructions or proof of concept
- Assessment of potential impact and any suggested remediation

## Scope

Security reports are particularly welcome in the following areas:

- **Cursor control & native C shim:** CoreGraphics cursor read/warp calls (`crates/insomniac-core/csrc/insomniac_cg.c`), display bounds clamping, and memory safety across the Rust/C FFI boundary, including the C ABI the menubar app uses (`crates/insomniac-ffi/`).
- **IOKit power assertions & sleep/wake lifecycle:** Power assertion creation/release, display-sleep policy enforcement, and sleep/wake handling in `apps/menubar/`.
- **Local configuration, status, and metrics files:** Parsing and atomic persistence under `~/Library/Application Support/insomniac/` (including config injection, malformed input crashes, or symlink/path handling).
- **Release & supply-chain security:** Apple Developer ID signing and notarization, GitHub Actions release workflow isolation, Homebrew tap dispatch, and [Packslip](https://packslip.dev/) / GitHub Build Provenance attestation verification.

## Response Timeline

- **Acknowledgement:** Within **3 business days** of submission.
- **Triage & status update:** Within **7 days**, including confirmation of scope and expected remediation path.
- **Coordinated disclosure:** Once a fix is prepared and verified, we will coordinate release timing and publish a security advisory. We are happy to credit reporters in the advisory unless you prefer to remain anonymous.

## Verifying Official Releases

Official releases are published on [`ShipWorthyAI/insomniac` GitHub Releases](https://github.com/ShipWorthyAI/insomniac/releases) with Apple Developer ID signatures and notarization (for the `.dmg`), SHA-256 checksums (`checksums.txt`), Sigstore-signed Packslip bundles (`packslip.sigstore.json`), and GitHub Build Provenance attestations. See the [Verify Release Artifacts](README.md#verify-release-artifacts) section in [`README.md`](README.md) for verification commands.
