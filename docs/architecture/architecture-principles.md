# Architecture principles

Lifecycle status: current implementation

1. **Strict gates.** A gate passes only on recorded evidence. No waiver, skip or "not run" pass exists.
2. **State is authoritative.** `.burner/state.json` is the source of truth. Conversation memory is not.
3. **IDs, not bodies.** Mutating tools return IDs and status. Stored content is referenced, not echoed.
4. **Agents stage, humans execute.** Mandatory-approval operations are staged, never run by the plugin.
5. **Offline first.** The control plane is optional. Burner works without it and degrades safely.
6. **Deterministic checks.** Schema validation uses a small, closed JSON Schema subset (`crates/burner-core/src/schema.rs`) so results are reproducible.
7. **Tighten only.** Project policy can only make rules stricter. User policy is preferences only.
8. **Structural limits.** Functions are at most 50 lines, files at most 300 lines, nesting depth 1, cyclomatic complexity at most 10 (`AGENTS.md`, enforced by `structure-check`).
