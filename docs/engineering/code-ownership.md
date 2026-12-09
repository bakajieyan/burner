# Code ownership

Lifecycle status: current implementation

Code owners are listed in `.github/CODEOWNERS`. That file is the source of truth; this document does not restate the owners.

- A change to an owned path needs review from its owner before it lands on `main`.
- For Burner's own worker delegation, a worker contract lists the paths it may write (`owned_paths`). Overlapping writer contracts need isolated worktrees.
