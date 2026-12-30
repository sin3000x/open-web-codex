# open-web-codex

Build a self-hosted browser workbench on the official Codex Runtime.
Ship for one user and one Profile. Keep ownership explicit. Avoid speculative infrastructure.

## Working rules

- Inspect unfinished work and component guides first. Preserve unrelated edits.
  Start at [docs/README.md](docs/README.md). Read the relevant ownership, security,
  evidence and plan sections. The Thread/Turn redesign is pending.
- Trace the owner, typed inputs and outputs, capability gate, persistence scope and
  acceptance checks. Fix the cause in its owner. Reproduce failures, test recovery
  and denial, bound diagnostics and measure critical paths.
- Keep one contract across callers, fixtures, seeds, generated outputs, tests and
  docs. Remove obsolete paths. No compatibility layers, guessed defaults, dual
  reads/writes or startup migrations. Verify clean initialization and explicit rebuilds.
- Review the diff and verify each purpose separately before committing. Put lasting
  rules and reasons in the relevant current document. Keep history in Git.

## Boundaries

- Follow [architecture](docs/architecture.md) and [security](docs/security-model.md).
  Browser uses only authenticated, bounded Platform DTOs. Check organization, user,
  Profile, resource owner and grants on every path. Persist approvals and events before fan-out.
- Codex owns execution and history. Never emulate Runtime features or change hidden
  Profile configuration. Require typed discovery or generated contracts for Runtime
  features. Live, replayed and persisted views must converge.
- Validate Workspace cwd on start, resume and update. Only explicit Workspace actions
  provision checkouts. Keep Copilot selection explicit, discovery inside trusted roots
  and business logic in Tools. See the [Copilot guide](docs/developers/copilot/README.md).
- Give async operations stable identity and typed outcomes. Handle cancellation,
  rejection, failure, timeout, interruption and stale delivery. Bound recovery and
  preserve causes. Require an explicit idempotency key and retry contract for side effects.

## Checks

- Follow [Web rules](apps/web/AGENTS.md) and [Codex rules](codex/AGENTS.md) in scope.
  Use scripts/test-web-rust.sh and scripts/test-codex.sh respectively.
- Before editing Runtime source run scripts/codex-upstream-status.sh and
  scripts/codex-customization-status.sh. Follow the [patch map](docs/custom-codex-patch-map.md)
  and [sync procedure](docs/codex-upstream-sync.md). Only retain-core may remain.
- Generate protocol Schema, TypeScript and capabilities from Rust only. On changes
  regenerate, run owner schema_fixtures, Web and Codex checks, formatting, relevant
  TUI snapshots and real npm run smoke:codex-app-server for initialize and thread/list.
