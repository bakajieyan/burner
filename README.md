<div align="left">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/header.png" />
    <img width="100%" src="./assets/readme/header.gif" alt="BURNER — strict 11-phase delivery gates. A BAKA product. A halftone flame jets from a computer." />
  </picture>
</div>

<br>

<div align="left">
  <img src="https://img.shields.io/badge/GROK%20BUILD-PLUGIN-18181B?style=for-the-badge&labelColor=08080C" alt="Grok Build plugin" />
  <img src="https://img.shields.io/badge/RUST-1.88%2B-18181B?style=for-the-badge&labelColor=08080C&logo=rust&logoColor=FFFFFF" alt="Rust 1.88+" />
  <img src="https://img.shields.io/badge/LICENSE-APACHE--2.0-18181B?style=for-the-badge&labelColor=08080C" alt="Apache-2.0" />
  <img src="https://img.shields.io/badge/TOKENS-BURNED-FF3B1A?style=for-the-badge&labelColor=08080C" alt="Tokens: burned" />
</div>

---

**Burner** is a Grok Build plugin that walks one software change at a time through a strict 11-phase lifecycle with gates G0–G15. A Rust MCP server records requirements, artifacts, checks, approvals and audit entries under `.burner/` in your workspace, and refuses to pass a gate without recorded evidence.

> _Burns tokens, not production._

### `[00]` WHY "BURNER"

It is called Burner because it might burn many tokens. Every gate wants real evidence: artifacts on disk, checks that actually ran, an independent review, a completeness ledger, a filled-in docs tree. The agent produces all of it, records it, and re-evaluates until the gate passes. That costs tokens. A production incident costs more.

Burner burns them on purpose, and only once:

- **No duplicate echo.** Mutating tools return IDs and status, and agents reference those IDs instead of repeating stored content. The guard telemetry counts every duplicate echo it catches.
- **MCP metadata.** Every `burner_*` tool declares MCP `annotations` (`readOnlyHint`, `destructiveHint`, `idempotentHint`, `openWorldHint`), and successful object-valued tool calls return `structuredContent` alongside the JSON text payload.
- **Budgets.** Tool responses carry a summary of about 2k tokens, with a hard cap of 8k; anything larger is offloaded to a blob and paged.
- **Delegation only when it pays.** Subagents run one level deep under a worker contract, with a task prompt of at most 500 tokens and a receipt of at most 300.

### `[01]` WHAT IT DOES

- **Strict, no waivers.** Only a `passed` check counts. `not_executed`, `unavailable` and the other nine states never pass a gate.
- **Evidence is real.** Artifacts are registered with a SHA-256 digest of the file on disk; tampering or rollback invalidates later evidence.
- **Non-blocking.** The agent never stops to ask. Ambiguities become recorded assumptions, and operations that need a human (production deployments, destructive database operations, credential changes, external publication) are staged under `.burner/staged/` for you to run.
- **One command.** `/burner` identifies the current phase and does the next step.
- **Named conventions.** Each convention ships as a skill. Branches follow `burner-conventional-branch` and commits follow `burner-conventional-commits`; `burner_commit_lint` checks both. Integration tests follow `burner-integration-tests`, release notes and postmortems follow `burner-internal-comms`, and services log wide events per `burner-logging`. The scaffolded docs point to the same skills.
- **Environment strategy.** `burner-environments` defines local, development, integration, staging, canary, production and ephemeral previews, each with a data class and deployment mode. Every promotion gate (G9 to G14) needs an `environment` record for the same artifact digest, with every policy in place and no unreconciled drift.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-lifecycle.png" />
  <img width="100%" src="./assets/readme/diagram-lifecycle.gif" alt="Lifecycle: phases 1 to 3 (discovery, domain-driven design, formal specification; gates G0 to G2), phases 4 to 6 (TDD and trunk development, CI and QA, trunk validation and build; gates G3 to G8), phases 7 to 10 (environment promotion, release management, canary, production; gates G9 to G14) and phase 11 (maintenance; gate G15). Rollback and roll-forward invalidate later gates, artifacts and checks." />
</picture>

| Phases                                                               | Gates  | Skill                         |
| -------------------------------------------------------------------- | ------ | ----------------------------- |
| 1–3 Discovery, domain-driven design, formal specification            | G0–G2  | `burner-phase-discovery-spec` |
| 4–6 TDD and trunk development, CI and QA, trunk validation and build | G3–G8  | `burner-phase-dev-ci`         |
| 7–10 Environment promotion, release management, canary, production   | G9–G14 | `burner-phase-release-prod`   |
| 11 Maintenance and improvement                                       | G15    | `burner-phase-maintain`       |

The phase skills call on the supporting skills `burner-audit`, `burner-review`, `burner-verify`, `burner-completeness`, `burner-environments`, `burner-conventional-branch`, `burner-conventional-commits`, `burner-integration-tests`, `burner-internal-comms` and `burner-logging`.

### `[02]` ARCHITECTURE

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-architecture.png" />
  <img width="100%" src="./assets/readme/diagram-architecture.gif" alt="Architecture: the Grok Build agent (the /burner command, rules, fourteen skills, six subagents) talks to burner-mcp over stdio. burner-mcp writes .burner/ (state.json, the hash-chained audit log, blobs and staged approvals) atomically under a lock, and optionally syncs with a self-hosted control plane over HMAC-signed HTTP. A human approves staged operations with the burner-mcp CLI." />
</picture>

### `[03]` GATES

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-gates.png" />
  <img width="100%" src="./assets/readme/diagram-gates.gif" alt="Gate evaluation: artifacts whose SHA-256 matches the file on disk, checks where only passed counts, no open blocking findings, human-decided revision-bound approvals and no active kill switches feed a gate. It either passes to burner_phase_transition or blocks with listed reasons and no waiver." />
</picture>

### `[04]` ENVIRONMENTS

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-environments.png" />
  <img width="100%" src="./assets/readme/diagram-environments.gif" alt="Environment promotion: local, development (G9), integration (G10), staging (G11), canary (G13) and production (G14), each with its data class and deployment mode, all running the same artifact digest. Ephemeral previews tear down automatically." />
</picture>

Each promotion gate needs an `environment` record (see the `burner-environments` skill) for its target and every environment before it, naming the same artifact digest, with every policy in place and no unreconciled drift.

### `[05]` DELEGATION

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-delegation.png" />
  <img width="100%" src="./assets/readme/diagram-delegation.gif" alt="Delegation: the primary agent creates a worker contract with owned paths, required checks and a lease; the worker runs in an isolated copy and records a receipt; an independent verifier re-runs the checks before the gate counts them." />
</picture>

### `[06]` GIT AND RELEASE

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-git-release.png" />
  <img width="100%" src="./assets/readme/diagram-git-release.gif" alt="Git and release: a short-lived conventional branch, linted conventional commits, rebased onto main with conflicts fixed, fast-forwarded into main without squash or merge commits; Release Please opens the release PR and the tag is tied to the tested commit and the attested artifact digest." />
</picture>

`main` only moves by fast-forward: rebase the branch onto `main`, fix conflicts, and push. Squash merges and merge commits are refused, so every commit on `main` is a linted Conventional Commit.

### `[07]` INSTALL

From the Grok Build marketplace, install **Burner**. To install manually, download `burner-plugin-<version>.zip` from [GitHub Releases](https://github.com/bakajieyan/burner/releases), verify it against `SHA256SUMS` and its signed build provenance (`gh attestation verify burner-plugin-<version>.zip --repo bakajieyan/burner`), and unpack it as a local plugin. Each release also ships `release-manifest.json`, which ties the tag to the tested commit, its CI run and every artifact digest.

The plugin ships native `burner-mcp` binaries for Windows, macOS, Linux (glibc) and Linux (musl, such as Alpine), each on x64 and arm64, behind one `mcp.json`. On macOS and Linux the `bin/burner-mcp` sh launcher picks the binary for the OS, CPU and C library. On Windows the same command resolves to `bin/burner-mcp.exe`, an x64 build that also runs on Windows on Arm; the native arm64 build is in `bin/windows-arm64/`.

Every release also attaches standalone archives of `burner-mcp` and `burner-control-plane` for each platform (`burner-<version>-<os>-<arch>.zip` or `.tar.gz`). Windows binaries are code-signed only when the release is approved in the protected `release-signing` environment. Without that approval they ship unsigned.

To build and install from source (Rust 1.88+):

```powershell
# Windows
./scripts/install-local.ps1
```

```sh
# macOS / Linux
./scripts/install-local.sh
```

Both scripts build `burner-mcp` in release mode and copy the plugin into `~/.cursor/plugins/local/burner`. Reload the window afterwards.

### `[08]` USE

Run `/burner` in a workspace. Burner auto-initializes `.burner/`, reports the current phase and the next missing gate requirement, and works through it. The plugin's `stop` hook (`hooks/hooks.json`, running `bin/burner-mcp hook stop`) keeps an active change moving across turns; it stops at completion, on a kill switch, on a staged human approval, or after five follow-ups.

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-approvals.png" />
  <img width="100%" src="./assets/readme/diagram-approvals.gif" alt="Staged approvals: the agent stages a production deployment, destructive database operation, credential change or publication; Burner binds it to the current commit and artifact digest under .burner/staged; a human approves or rejects it with the burner-mcp CLI and runs it; the decision enters the audit hash chain." />
</picture>

Human-only steps are staged. Approve or reject a staged operation from a terminal:

```sh
burner-mcp approval <approval-id> --approve --approver "Your Name"
burner-mcp execution <approval-id> --result "deployed v1.2.0 to staging"
```

Six subagents ship in `agents/` with sample model pins in `definitions/models.json`: decider, planner and researcher (Opus, readonly), worker (Haiku), verifier (Sonnet, runs checks, no source edits) and reviewer (Sonnet, readonly). By default the primary agent works with the skills alone.

### `[09]` CONTROL PLANE (OPTIONAL)

<picture>
  <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/diagram-control-plane.png" />
  <img width="100%" src="./assets/readme/diagram-control-plane.gif" alt="Control plane: baseline, team, project and user policy layers merge into a signed bundle; burner-mcp syncs it over HMAC-signed HTTP, checks organization, release, feature and connector kill switches before each promotion, and ships the audit chain back." />
</picture>

`burner-control-plane` is a self-hosted HTTP server for teams. It serves signed policy bundles, kill switches, a metadata-only audit ingest and tracker sync deduplication across a bounded worker pool so slow clients do not stall other requests. Policy layers only tighten the baseline. It logs one JSON wide event per request on stderr (request ID, method, path, project, status, outcome, duration, version and commit), never tokens or bodies.

```sh
BURNER_CP_ADDR=127.0.0.1:8787 \
BURNER_CP_DATA_DIR=./cp-data \
BURNER_CP_SIGNING_KEY=<org-signing-key> \
BURNER_CP_ADMIN_TOKEN=<admin-token> \
burner-control-plane
```

A `Dockerfile` and loopback-only `docker-compose.yml` (`127.0.0.1:8787:8787`) are also included for container deployments behind a TLS-terminating proxy.

Set the plugin variable `BURNER_CONTROL_PLANE_URL` to the server URL, and `BURNER_CP_PINNED_KEY` (the same signing key) in the environment that launches Grok Build. If the cached bundle is older than 24 hours, the team layer is ignored and results carry a `control-plane-stale` note; cached kill switches stay in force regardless of age. The client is plain HTTP; see [SECURITY.md](SECURITY.md).

### `[10]` DEVELOPMENT

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -q -p structure-check
```

### `[11]` BUY ME A COCA-COLA ZERO

If it saved you an afternoon, a Coca-Cola Zero keeps the fool building.

<details>
<summary><strong>Donation addresses</strong></summary>

Send **USDC or USDT only**, on a network shown under that address. Anything else, or a network that is not listed, may be lost. No memo or tag is needed.

`0x904cb9a9c21c27e49241ba9f95e5d7ad252b493f`

<p>
  <img alt="Ethereum USDC and USDT" src="https://img.shields.io/badge/Ethereum-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=ethereum&logoColor=white">
  <img alt="Arbitrum One USDC and USDT" src="https://img.shields.io/badge/Arbitrum%20One-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=arbitrum&logoColor=white">
  <img alt="Avalanche C-Chain USDC and USDT" src="https://img.shields.io/badge/Avalanche%20C--Chain-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=avalanche&logoColor=white">
  <img alt="Optimism USDC and USDT" src="https://img.shields.io/badge/Optimism-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=optimism&logoColor=white">
  <img alt="Polygon USDC and USDT" src="https://img.shields.io/badge/Polygon-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=polygon&logoColor=white">
  <img alt="X Layer USDC and USDT" src="https://img.shields.io/badge/X%20Layer-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Unichain USDC" src="https://img.shields.io/badge/Unichain-USDC-08080C?style=flat-square&labelColor=18181B">
  <img alt="Monad USDC" src="https://img.shields.io/badge/Monad-USDC-08080C?style=flat-square&labelColor=18181B">
  <img alt="OKTC USDC and USDT" src="https://img.shields.io/badge/OKTC-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Base USDC" src="https://img.shields.io/badge/Base-USDC-08080C?style=flat-square&labelColor=18181B&logo=coinbase&logoColor=white">
  <img alt="Polygon USDC.e" src="https://img.shields.io/badge/Polygon%20USDC.e-USDC-08080C?style=flat-square&labelColor=18181B&logo=polygon&logoColor=white">
  <img alt="X Layer bridged USDC" src="https://img.shields.io/badge/X%20Layer%20bridged-USDC-08080C?style=flat-square&labelColor=18181B">
  <img alt="Arc USDC" src="https://img.shields.io/badge/Arc-USDC-08080C?style=flat-square&labelColor=18181B">
  <img alt="Optimism USDT0" src="https://img.shields.io/badge/Optimism%20USDT0-USDT-08080C?style=flat-square&labelColor=18181B&logo=optimism&logoColor=white">
  <img alt="X Layer USDT0" src="https://img.shields.io/badge/X%20Layer%20USDT0-USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Unichain USDT0" src="https://img.shields.io/badge/Unichain%20USDT0-USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Monad USDT0" src="https://img.shields.io/badge/Monad%20USDT0-USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Berachain USDT0" src="https://img.shields.io/badge/Berachain%20USDT0-USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Plasma USDT" src="https://img.shields.io/badge/Plasma-USDT-08080C?style=flat-square&labelColor=18181B">
  <img alt="Tempo USDT" src="https://img.shields.io/badge/Tempo-USDT-08080C?style=flat-square&labelColor=18181B">
</p>

`TQWV14xH6TA9XzFXmhaF5TNZFHUq7gMaAA`

<p>
  <img alt="Tron TRC-20 USDT" src="https://img.shields.io/badge/Tron%20TRC--20-USDT-08080C?style=flat-square&labelColor=18181B&logo=tron&logoColor=white">
</p>

`BsURK52JUENa2cXeUMmfKJSgNzLhBWKjRxyz1nCVQ7Me`

<p>
  <img alt="Solana USDC and USDT" src="https://img.shields.io/badge/Solana-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=solana&logoColor=white">
</p>

`UQCaLLL5BPXptkgBeLBplckwpM0cwKXAovLmf_RmUhUdgcnC`

<p>
  <img alt="TON USDT" src="https://img.shields.io/badge/TON-USDT-08080C?style=flat-square&labelColor=18181B&logo=ton&logoColor=white">
</p>

`0x9e8cc5f673d82ed6e2d6e88360a32b9af6eff33253b73dd8f0e29771a0de4407`

<p>
  <img alt="Aptos USDC and USDT" src="https://img.shields.io/badge/Aptos-USDC%20%C2%B7%20USDT-08080C?style=flat-square&labelColor=18181B&logo=aptos&logoColor=white">
</p>

`0x8c331111e6a898d2b40ec67dfb12f085b17e2db352810548b17f84ac574eab4b`

<p>
  <img alt="Sui USDC" src="https://img.shields.io/badge/Sui-USDC-08080C?style=flat-square&labelColor=18181B&logo=sui&logoColor=white">
</p>

</details>

### `[12]` LICENSE

Apache-2.0. See [LICENSE](LICENSE) and [NOTICE](NOTICE). The BAKA name, symbol and endorsement line are not covered by the license; see [TRADEMARKS.md](TRADEMARKS.md).

---

<div align="left">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="./assets/readme/footer.png" />
    <img width="100%" src="./assets/readme/footer.gif" alt="Burner, a BAKA product." />
  </picture>
</div>
