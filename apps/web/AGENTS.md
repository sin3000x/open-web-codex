# Web platform

Apply the root guide. Before changing behavior read the architecture, security
model, capability baseline and development plan under docs/.

- src/WebApp.tsx owns presentation. src/services/webClient.ts adapts UI calls
  to browser/client.ts, the authenticated REST/WebSocket transport. Authenticate
  /api/events/ws in the first frame and consume tenant-filtered durable events.
- server/ owns HTTP, WebSocket, auth, DTO mapping, wiring and static assets.
  Keep routes thin and enforce current ownership at authorization entry points.
- Under crates/, platform-contracts owns browser DTOs, profile-host owns the
  native app-server JSONL process, run-orchestrator and git-runtime own leases,
  recovery, mirrors and managed Workspaces. provider-service orchestrates typed
  Provider CRUD. Keep credentials in secret-store.

## Checks

- From apps/web run npm run check:no-desktop. For browser changes also run
  npm run lint, npm run typecheck, npm run test and npm run build.
- For platform Rust run cargo fmt --all --check in apps/web and
  ./scripts/test-web-rust.sh from the repository root.
- For security or persistence also run ignored PostgreSQL integration tests
  with a disposable TEST_DATABASE_URL. Apply root protocol gates when relevant.
