# TODO

**Open maintainer work is tracked in Backlog.md** (external contributors can open GitHub issues and PRs directly). Maintainers use the CLI to list, view, and update tasks:

```bash
backlog task list --plain
backlog task view <TASK-ID> --plain
backlog search "query" --plain
```

This file records **current verification status** only. It does not replace Backlog or GitHub Issues for planning or completion tracking.

## Verification snapshot

Re-run these from the repository root with mise-managed toolchains:

| Surface | Commands | Scope |
|---------|----------|-------|
| Full verification gate | `make check` | CI workflow (`fmt-check`, `version-check`, `build`, `test`, `clippy`) |
| Source version consistency | `scripts/version.sh check`, `make version-check` | Release workflow (`Cargo.toml` and `tauri.conf.json`) |
| CLI build, test, help & version | `make build`, `make test`, `mise exec -- cargo run -p insomniac -- --help`, `mise exec -- cargo run -p insomniac -- --version` | CLI contract |
| Menubar compile check | `mise exec -- cargo check -p insomniac-menubar` | Menubar crate |

## Historical note

The original implementation followed the phase breakdown in [`PLAN.md`](PLAN.md) (project setup through build & docs). **Do not infer "all phases done" from this file**—use Backlog, GitHub Issues, and the verification commands above for the current state.
