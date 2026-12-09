# Code review policy

Lifecycle status: current implementation

Two review layers apply.

1. **Repository review.** Pull requests are reviewed before they land on `main`. The required reviewers and their enforcement live in GitHub branch protection and `.github/CODEOWNERS`. Branch protection settings are not stored in this repository, so they are not verified here.
2. **Burner gate review (G4).** The G4 gate requires at least one `review` evidence record. The required depth comes from the effective policy (`min_review_depth`). Review rounds are capped by `max_review_rounds`. Each finding is deduplicated by `dedup_key`. Blocking findings must be resolved or escalated before G4 passes.

Reviewers do not approve their own work. A finding is closed only with resolution evidence.
