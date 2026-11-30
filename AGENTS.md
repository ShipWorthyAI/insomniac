# Agent guide — Insomniac

## Project context

Insomniac is a macOS cursor-blink utility implemented in Rust:

- **CLI:** `crates/insomniac/` — see [`crates/insomniac/README.md`](crates/insomniac/README.md)
- **Core library:** `crates/insomniac-core/` — config, blink, mouse, C shim
- **Menubar app:** `apps/menubar/` — Tauri v2 macOS app (`ai.shipworthy.insomniac`; requires `cargo-tauri` from mise)

The CLI must match [`docs/CLI_CONTRACT.md`](docs/CLI_CONTRACT.md).

## Task management

**Maintainers and repository agents use Backlog.md for open work.** Do not treat `TODO.md` or `PLAN.md` phase lists as live task queues.

External contributors without `backlog` installed do **not** need it for normal GitHub issues or pull requests (see [`CONTRIBUTING.md`](CONTRIBUTING.md)).

The `.backlog/` directory is **committed to git** as the shared task-tracking source (not gitignored).

```bash
backlog instructions overview
backlog task list --plain
backlog task view <TASK-ID> --plain
```

Do not edit `.backlog/tasks/*.md` directly—use the `backlog` CLI.

### Task status workflow (required for maintainers/agents)

Before any implementation work on a Backlog task — including when the orchestrator spawns a subagent — mark it **In Progress** first:

```bash
backlog task edit <TASK-ID> -s "In Progress"
```

Only after that: read the task, implement, verify, check acceptance criteria, write `final-summary`, and mark **Done**. Never jump from **To Do** straight to **Done**.

## Verification commands

The full verification gate is `make check` (format, version-check, build, test, clippy). CI runs the same gate via [`.github/workflows/ci.yml`](.github/workflows/ci.yml).

From the repository root (prefer `mise exec --` in fresh shells):

```bash
make check
mise exec -- cargo run -p insomniac -- --help
mise exec -- cargo run -p insomniac -- --version
mise exec -- cargo check -p insomniac-menubar
cd apps/menubar && mise exec -- cargo tauri dev
```

## Docs to keep aligned

When changing layout, commands, or verification status, update as needed:

- [`README.md`](README.md) — user and contributor entry point
- [`CONTRIBUTING.md`](CONTRIBUTING.md) — contributor workflow and standards
- [`PLAN.md`](PLAN.md) — architecture and historical phases
- [`TODO.md`](TODO.md) — verification status snapshot (not a task list)

---

<!-- BACKLOG.MD GUIDELINES START -->
<CRITICAL_INSTRUCTION>

## Backlog.md Workflow

This project uses Backlog.md for task and project management.

**For every user request in this project, run `backlog instructions overview` before answering or taking action.**

Use the overview to decide whether to search, read, create, or update Backlog tasks.

Use the detailed guides when needed:
- `backlog instructions task-creation` for creating or splitting tasks
- `backlog instructions task-execution` for planning and implementation workflow
- `backlog instructions task-finalization` for completion and handoff

Use `backlog <command> --help` before running unfamiliar commands. Help shows options, fields, and examples.

Do not edit Backlog task, draft, document, decision, or milestone markdown files directly. Use the `backlog` CLI so metadata, relationships, and history stay consistent.

</CRITICAL_INSTRUCTION>
<!-- BACKLOG.MD GUIDELINES END -->
