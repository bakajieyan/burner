# G4 review findings (round 1)

Lifecycle status: current implementation

Reviewer: independent read-only review (burner-reviewer subagent).
Scope: commits 59db0bd, 0b1e803, cf63d7e, 91e6e26 on `feature/repo-gap-closure`.
Verdict: PASS (0 critical, 0 high).

| Dedup key | Severity | Location | Summary | Status |
| --- | --- | --- | --- | --- |
| g4-r1-tracker-sync-idempotent-hint | low | crates/burner-mcp/src/definitions.rs | `burner_tracker_sync` missing from idempotentHint list | resolved |
| g4-r1-installer-platform-slot | medium | scripts/install-local.sh | Platform slot omits amd64 mapping and musl suffix used by bin/burner-mcp | resolved |
| g4-r1-installer-inplace-copy | medium | scripts/install-local.sh | Copies over a running binary in place | resolved |
| g4-r1-installer-cargo-metadata-pipe | low | scripts/install-local.sh | cargo metadata failure masked by pipe | resolved |
| g4-r1-contributing-macos-ci-claim | medium | CONTRIBUTING.md | Claims macOS CI, ci.yml matrix does not include macOS | resolved |
| g4-r1-ci-policy-macos-claim | medium | docs/delivery/ci-policy.md | Claims macOS in check matrix, ci.yml does not include it | resolved |
| g4-r1-schema-change-id-pattern | low | docs/architecture/schemas/next-step.schema.json | `^chg-` pattern over-constrains change_id | resolved |
| g4-r1-api-contract-bind-failure | info | docs/architecture/api-contracts.md | Bind-failure exit behavior marked unconfirmed; main.rs exits with code 1 | resolved |

Status: all 8 findings resolved and verified with `cargo fmt`, `cargo clippy`, `cargo test -p burner-mcp`, `structure-check`, and `sh -n scripts/install-local.sh`.
