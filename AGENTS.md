---
name: code-structural-limits
description: Enforces strict code complexity, nesting, file-size, and function-size limits. Use when writing, modifying, refactoring, reviewing, or validating source code.
---

# Code Structural Limits

All limits are mandatory:

| Metric                         | Maximum |
| ------------------------------ | ------: |
| Cyclomatic complexity/function |      10 |
| Control-flow nesting depth     |       1 |
| Physical lines/file            |     300 |
| Physical lines/function        |      50 |

## Rules

1. **Complexity:** Keep cyclomatic complexity ≤ 10. Simplify branching and extract cohesive operations.
2. **Nesting:** Never nest control-flow constructs. Prefer guard clauses, early returns, and extracted functions.
3. **Files:** Keep source files ≤ 300 physical lines, including blank lines and comments. Split by cohesive responsibility.
4. **Functions:** Keep functions ≤ 50 physical lines, including declarations, comments, and blank lines. Apply to methods, closures, callbacks, constructors, and anonymous functions.

## Implementation

- Design within limits from the beginning.
- Prefer cohesive modules and single-responsibility functions.
- Use descriptive names and explicit control flow.
- Refactor violations before completion.
- Preserve behavior and testability.

## Anti-Gaming

NEVER:

- Create meaningless wrappers or helper functions.
- Hide complexity in callbacks, closures, or abstractions.
- Split files arbitrarily.
- Manipulate formatting to evade line limits.
- Sacrifice readability or cohesion to satisfy metrics.

## Completion Gate

- [ ] Complexity ≤ 10.
- [ ] Nesting ≤ 1.
- [ ] File ≤ 300 lines.
- [ ] Function ≤ 50 lines.
- [ ] Automated validation passes.
- [ ] No artificial decomposition.
- [ ] Relevant tests pass.

**Principle:** Structural simplicity is mandatory. Numerical compliance must never come at the expense of maintainability, readability, cohesion, or correctness.
