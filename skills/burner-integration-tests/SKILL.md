---
name: burner-integration-tests
description: Write integration tests against real infrastructure in disposable Testcontainers instead of mocks: databases, caches, queues and migrations. Use in Phase 5 (CI and QA, G4-G6) or whenever /burner work adds or changes code that talks to infrastructure.
---

# Integration tests with Testcontainers

## When

Use a container whenever behavior depends on real infrastructure: data access against a real database engine, schema migrations, cache semantics, message delivery, or several services on one network. Mocks stay for pure units; they never stand in for infrastructure in an integration test.

## Rules

1. **Real engine, pinned image.** Run the same engine and major version as production (`postgres:16-alpine`, not "a Postgres"). Pin the tag; never `latest`.
2. **Start once, reset per test.** Start containers in a shared fixture per test class or suite; give each test a clean state by truncating tables or restoring a snapshot, never by sharing data between tests.
3. **Wait for readiness.** Use the library's wait strategies (log line, port, health check), not sleeps.
4. **Random host ports.** Read the mapped port and connection string from the container; never hard-code ports.
5. **Migrations under test.** Apply the real migrations to an empty database, run them forward, and for expand-and-contract changes run the old and new application version against the same schema.
6. **Networks for multi-service tests.** Put containers on one test network and address them by alias.
7. **Clean up.** Containers stop when the fixture ends; nothing leaks between runs.
8. **Synthetic data only.** Integration environments never see production data (see `burner-environments`).

## Evidence

- Record the run with `burner_check_record` (gate G5, a passed state with the exact command).
- No container runtime on the runner means the integration check is `unavailable`, never `passed`; record that and hold the gate.
- Register the report as `test-report` (G5) and migration results as `migration-report` (G10).

## Shape of a test

1. Arrange: fixture-provided container connection; seed only what this test needs.
2. Act: call the real code path (repository, handler, consumer).
3. Assert: read back through the real infrastructure, not through the code under test's cache.
