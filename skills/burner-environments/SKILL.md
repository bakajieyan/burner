---
name: burner-environments
description: Burner environment strategy: promote one immutable artifact through development, integration, staging, canary and production, with the data, deployment mode and policies each environment requires. Use in Phases 7, 9 and 10 (G9-G11, G13, G14), for preview environments, or when a gate reports an environment record problem.
---

# Environment strategy

## Environments

| Environment | Purpose | Data | Deployment | Gate |
| --- | --- | --- | --- | --- |
| `local` | Developer workflow | synthetic | manual | |
| `development` | Early shared testing | synthetic | automated | G9 |
| `integration` | Cross-service verification | synthetic | automated | G10 |
| `staging` | Production-like acceptance | synthetic or anonymized | automated | G11 |
| `canary` | Limited production exposure | production, under production controls | controlled | G13 |
| `production` | Live operation | production | approved-automated | G14 |
| `preview` | Ephemeral pull request preview | synthetic | automated | |

Promotion is strictly in that order, and every environment runs the **same immutable artifact**: never rebuild per environment.

## Recording a deployment

After deploying, record it with `burner_practice_record`, practice `environment`:

```json
{
  "environment": "staging",
  "artifact_digest": "<sha256 of the registered immutable-artifact>",
  "data": "anonymized",
  "deployment": "automated",
  "policies": {
    "infrastructure_as_code": true, "scoped_secrets": true, "separate_permissions": true,
    "configuration_validated": true, "database_isolated": true, "network_isolated": true,
    "observability": true
  },
  "drift": "none"
}
```

A record with the wrong data class or deployment mode is refused. A gate blocks when:

- the target environment, or any environment before it, has no record;
- a record names a different artifact than the current `immutable-artifact` digest;
- any policy is `false`;
- `drift` is `detected`. Investigate, reconcile the environment to its code definition, then record it again with `drift: "reconciled"`.

## Policies

- **Infrastructure as Code:** every environment is defined in code; manual changes are drift.
- **Scoped secrets and separate permissions:** each environment has its own secrets and access; nothing is shared with production.
- **Configuration validation:** configuration is schema-checked before the deployment starts.
- **Database and network isolation:** no environment below canary can reach production data or networks.
- **Observability:** every environment emits wide events (see `burner-logging`).
- **Drift detection:** compare the live environment with its definition before each promotion; staging drift is investigated and reconciled, never ignored.

## Preview environments

Create ephemeral previews only when the infrastructure justifies the cost; never a permanent environment per branch. A `preview` record needs a `teardown` field naming the automated teardown (for example, "on pull request close").
