# open-web-codex

Build a self-hosted browser workbench on the official Codex Runtime.
Delivery is single-user, single-Profile. Keep all ownership scopes explicit.
Do not build multi-user flows, tenant administration or speculative frameworks.

## Before and after each change

1. Inspect unfinished work and applicable component guides. Preserve unrelated edits.
   Use docs/README.md to find authoritative documents. Read relevant sources first:
   docs/architecture.md (owners), docs/security-model.md (invariants),
   docs/capability-baseline.md (evidence), docs/development-plan.md (execution).
   Follow docs/product-vision.md and docs/roadmap.md for direction and stage order.
2. Trace authoritative data and execution. Record owner, typed inputs/outputs,
   capability gate, persistence scope and checks before implementing. Resolve
   conflicts explicitly. Split changes by owner. Early capabilities require a
   current dependency, an accepted boundary and executable acceptance. Record
   lasting new constraints in an ADR.
3. Fix the cause in its owner. Remove obsolete paths, reproduce failures in tests,
   verify recovery or explicit terminal errors and keep safe structured diagnostics.
   Measure performance, avoid repeated scans and keep critical paths small.
4. Check the final diff against the same rules, update affected current docs and
   verify before committing each purpose separately. Keep history in ADRs or Git.
   Plans and target designs are not evidence of delivered capabilities.

## Ownership and contracts

- Browser: presentation, interaction and disposable views of bounded platform DTOs.
  Only use the authenticated Web platform. No desktop shell, sidecar, proxy or
  second gateway. Never expose raw Runtime payloads, JSON-RPC, request IDs,
  absolute server paths, config key paths or credentials.
- Platform: resolve authorized records, enforce grants, own workflows, scheduling,
  approvals, Git orchestration, audit and durable projections. Persist events and
  approvals before fan-out. Scope records, processes, caches, subscriptions, model
  catalogs, grants and events by organization, user, Profile and resource owner.
  Require concurrent isolation and denial tests before enabling multiple users.
- Profile Host: isolated persistent CODEX_HOME, one primary app-server per Profile,
  typed versioned bridge and event normalization. Inject encrypted Provider Secrets
  only into the owned process. Never log secrets or include them in source or docs.
- Codex owns Threads, Turns, Items, history, context, compaction, memory, agents,
  Provider transport and Skill/Plugin/MCP discovery and execution. Never emulate
  these or mutate hidden Profile config. Rebuild projections from authoritative
  history. Live, replayed and persisted views must converge.
- Workspaces are independent authorized execution roots shared by Threads.
  Validate Codex cwd on start, resume and update. Only explicit Workspace actions
  provision clones/worktrees. Runs are scheduling and audit attempts.
- Use typed Runtime discovery, generated contracts or authoritative persisted
  platform capabilities. Advertise Runtime features only when reported. Never
  infer support from names, text, paths, versions, UI or errors.
- Keep one current project contract. Update all callers, fixtures, seeds, generated
  outputs, tests and docs together. No historical adapters, dual reads/writes,
  guessed defaults or startup migrations. Verify clean initialization and document
  explicit development rebuilds. Preserve official Codex behavior and restoration.
- Give async work stable identity and typed success, failure, rejection, cancellation,
  timeout and interruption. Handle races, refresh, replay and stale delivery.
  No masking, silent fallback or fabricated success. Bound and observe recovery,
  preserve causes and require an explicit idempotency key and contract for retries
  of non-idempotent operations.

## Copilot

Follow ADR-018 and ADR-019 in docs/adr/ for native execution, Task-selected packages and shared
Tools, with ADR-026 for single-agent warehouse business Tools. Supervisor prototypes
are regression evidence only. Discover packages by typed scan of the configured
trusted application root only. No prompt wiring, aliases, implicit discovery,
simulated readiness, model-visible transactions or projection-owned workflows.

- One authorized Workspace per Task with the same native cwd for root and children.
  Use Thread context and native collaboration. No Platform Task-to-Task APIs,
  private files, overlays, COW, snapshots, data revisions, registries or bindings.
- Use validated Workspace-relative paths for durable files. Reject absolute paths,
  traversal, symlink escapes, ambiguous source_ref and historical asset/Dataset IDs.
  Deterministic pair reuse belongs to domain Tools. No whole-dataset reuse gates.
- Providers own intermediate MCP Resource content. Only project exact authorized
  official Tool Item references with server and URI. No content copies, versioning,
  model-text inference or broker. Artifacts are final deliverables only, with
  independent authorization and retention. Producer IDs are provenance only.

## Codex changes and validation

- Follow apps/web/AGENTS.md and codex/AGENTS.md in their scopes. Run Rust tests
  through scripts/test-web-rust.sh and scripts/test-codex.sh respectively.
  Check Web types and relevant tests, integration contracts, Codex formatting
  and TUI snapshots as applicable. Cover denial, restart, interruption,
  concurrency and persistence for authorization and recovery changes.
- Before touching Runtime source run scripts/codex-upstream-status.sh and
  scripts/codex-customization-status.sh. Classify all non-generated differences
  in docs/custom-codex-patch-map.md as retain-core, upstreamed, move-out or drop.
  Only retain-core may remain. Before expanding any patch document why config,
  app-server v2, packages and platform cannot suffice, minimal crate/files,
  typed I/O, gate, isolated tests, replay steps and upstream exit condition.
- Follow docs/codex-upstream-sync.md on a dedicated sync branch using
  scripts/sync-codex-upstream.sh --apply. Accept upstream structure first,
  then replay documented retained patches only.
- Generate protocol Schema, TypeScript and capabilities from Rust only. For
  protocol changes regenerate, run owner schema_fixtures, Web and Codex checks
  and real npm run smoke:codex-app-server covering initialize and thread/list.
