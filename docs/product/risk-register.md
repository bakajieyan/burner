# Risk register: close repository gaps and improve MCP tool calls

Lifecycle status: current implementation

| ID | Risk | Likelihood | Impact | Mitigation | Owner |
| --- | --- | --- | --- | --- | --- |
| RISK-001 | The Docker image has not been built successfully yet. The first attempt with the Rust 1.85 base image failed because a locked dependency needs rustc 1.88; the base image is now 1.88, and the `--locked` build and runtime user are still unverified. | Medium | High | AC-006 build and run before release. | Unassigned |
| RISK-002 | `scripts/install-local.sh` has never run on macOS or Linux, and its `sed` parsing of `cargo metadata` output may fail. | Medium | Medium | `sh -n` in CI and a manual POSIX install (AC-004). | Unassigned |
| RISK-003 | MCP clients may not handle `annotations` or `structuredContent` in the expected way, because the change is not yet tested against a live client. | Low | Medium | Round-trip test and manual check in the Cursor client (AC-002, AC-003). | Unassigned |
| RISK-004 | The control plane speaks plain HTTP, so the admin token would travel in clear text if it were reachable from another host. | Low | High | `docker-compose.yml` publishes the port on `127.0.0.1` only. Remote access must go through a TLS-terminating reverse proxy on a trusted network (SECURITY.md). | Unassigned |
| RISK-005 | Most of the 78 scaffolded docs are still stubs, so G3 and G12 cannot pass until they are written. | High | High | Fill the docs that the change touches; track the rest in the completeness ledger. | Unassigned |
| RISK-006 | The `CODE_OF_CONDUCT.md` enforcement path relies on GitHub Security Advisories. No maintainer contact is named. | Low | Low | Name a maintainer contact in `.github/CODEOWNERS` or the file. | Unassigned |
