# Property-based testing

Lifecycle status: proposed future architecture

Not in use. Proposed properties, to be written as tests:

- Any sequence of transitions never reaches a phase past an unpassed gate (INV-001).
- No check state other than `passed` satisfies a gate (INV-002).
- Canonical JSON serialization is stable under key reordering.
