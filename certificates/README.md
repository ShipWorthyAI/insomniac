# Local Release Certificates (Maintainers Only)

This directory is for repository maintainers running [`scripts/setup-github-release-secrets.sh`](../scripts/setup-github-release-secrets.sh) to upload Apple Developer ID signing and App Store Connect notarization secrets to the GitHub `release` Environment.

Place local release-signing material (such as `.p12`, `.pfx`, and `.p8` files) here temporarily when configuring release secrets. These file extensions are ignored by git and must **never** be committed to the repository.
