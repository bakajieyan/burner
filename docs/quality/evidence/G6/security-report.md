# G6 evidence: security report

Lifecycle status: current implementation

Static analysis (SAST) executed on PR #19 head `942042871f6c91819c563db97674278f4281bd56`:

| Check | Result | Run |
| --- | --- | --- |
| CodeQL — Analyze (rust) | pass | https://github.com/bakajieyan/burner/actions/runs/48407636068 |
| CodeQL — Analyze (actions) | pass | https://github.com/bakajieyan/burner/actions/runs/48407636068 |
| CodeQL summary | pass | https://github.com/bakajieyan/burner/runs/148674440561 |

Security checklist (`docs/quality/security-checklist.md` / `SECURITY.md`):
- Workspace file reads refuse paths outside the workspace, inside `.burner/`, and secret files (`crates/burner-core/src/storage.rs`).
- Control-plane client speaks plain HTTP only; `docker-compose.yml` publishes on `127.0.0.1:8787:8787`.
- Audit ingest accepts metadata only and scrubs credentials.
- `SECURITY.md` aligned with `rules/burner-core.mdc` on external publication scope.

Local dependency audit note: `cargo-audit` is not installed locally (install task aborted by user); dependency advisories are not yet scanned locally.
