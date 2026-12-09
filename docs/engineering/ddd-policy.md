# Domain-driven design policy

Lifecycle status: current implementation

- The ubiquitous language is in `docs/domain/domain-glossary.md`. Use those terms in code, tests, docs and tool descriptions.
- Bounded contexts and their owned records are in `docs/domain/bounded-contexts.md`.
- Cross-context references are by ID only (`docs/domain/aggregates.md`).
- A new concept or context is added to the glossary and the context map (`docs/domain/context-map.md`) before it appears in code.
- Invariants that the model must keep are in `docs/domain/invariants.md`.
