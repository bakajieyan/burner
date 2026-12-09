# G4 evidence: CI report

Lifecycle status: current implementation

Pull request: https://github.com/bakajieyan/burner/pull/19
Head commit: `942042871f6c91819c563db97674278f4281bd56` (`9420428`)

Command: `gh pr checks 19 --watch --interval 20` (polled until every check completed).

| Check | Result | Run |
| --- | --- | --- |
| conventions | pass | https://github.com/bakajieyan/burner/actions/runs/48407648541 |
| check (ubuntu-latest) | pass | https://github.com/bakajieyan/burner/actions/runs/48407648541 |
| check (windows-latest) | pass | https://github.com/bakajieyan/burner/actions/runs/48407648541 |
| Analyze (rust) | pass | https://github.com/bakajieyan/burner/actions/runs/48407636068 |
| Analyze (actions) | pass | https://github.com/bakajieyan/burner/actions/runs/48407636068 |
| CodeQL | pass | https://github.com/bakajieyan/burner/runs/148674440561 |

Verdict: all six checks passed on the head commit. The CI run for head `942042871f6c91819c563db97674278f4281bd56` reports `conclusion: success`.
