# Vision

Lifecycle status: current implementation

Burner is a strict engineering lifecycle gatekeeper. It walks one change at a time through 11 phases and 16 gates (G0 to G15), and it records the evidence each gate needs.

It ships as:

- `burner-mcp`, a local stdio MCP server that exposes the `burner_*` tools to agents.
- `burner-control-plane`, an optional self-hosted HTTP service for signed policy bundles, kill switches and audit ingestion.
- Plugin assets (agents, skills, rules, commands) that Grok Build loads.

Principles:

- Gates only tighten. There is no waiver path. Only a recorded `passed` check satisfies a gate.
- The agent never executes mandatory-approval operations. It stages them for a human.
- Mutating tools return IDs and status, not stored content.
- Burner works offline. The control plane is optional and degrades safely when unreachable.

Non-goals: Burner does not host git, run CI pipelines or deploy software. It records and checks the results of those systems.
