# Web platform

Apply the root guide. Before changing behavior check the relevant sections of
[architecture](../../docs/architecture.md), [security](../../docs/security-model.md),
[verification](../../docs/capability-baseline.md) and [plan](../../docs/development-plan.md).

- Keep routes thin. Check current grants before resolving Runtime or file access.
  Authenticate /api/events/ws in the first frame and filter durable events by owner.
- From apps/web run npm run check:no-desktop. For browser changes also run
  npm run lint, npm run typecheck, npm run test and npm run build.
- For Rust run cargo fmt --all --check in apps/web and ./scripts/test-web-rust.sh
  from the root. For security or persistence also run ignored PostgreSQL tests
  with disposable TEST_DATABASE_URL databases. Cover denial, concurrency,
  restart, interruption and persistence. Apply root protocol checks when relevant.
