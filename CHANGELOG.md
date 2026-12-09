# Changelog

All notable changes are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- `burner_practice_record` takes a named `practice` (`feature-flag`, `slo`, `canonical-json`, ...) instead of a numbered section; `modernization` and `retirement` are separate practices.
- The README uses brand-generated art, all animated at 12 fps with still fallbacks for reduced motion: a header with a halftone burner flame, a footer, a social preview and lifecycle, architecture and gate diagrams.

### Added

- `scripts/install-local.ps1` builds `burner-mcp` and installs the plugin into `~/.cursor/plugins/local/burner`.
- `tools/structure-check` enforces the structural limits in CI.

## [0.1.0] - 2026-12-09

### Added

- `burner-mcp`: Rust MCP server over stdio with 35 tools covering the 11 phases, gates G0-G15, the artifact register, the 12 check states, staged approvals, completeness ledger, knowledge base, trackers, policy layers, kill switches, worker contracts, receipts, findings and the documentation tree validator.
- Hash-chained local audit log with tamper detection and secret redaction.
- Response contract: 2k-token summaries, 8k-token hard cap with paged blobs, and duplicate-echo guard telemetry.
- `burner-control-plane`: self-hosted HTTP server for signed policy bundles, kill switches, metadata-only audit ingest and tracker sync deduplication.
- Plugin assets: `/burner` command, three rules, eight skills and six subagents with sample Anthropic model pins.
- Fold-back evaluation definition for the six subagents (runs not yet executed).
