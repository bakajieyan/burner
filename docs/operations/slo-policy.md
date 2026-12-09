# SLO policy

Lifecycle status: proposed future architecture

No service level objectives are defined. Burner runs locally by default and the control plane is optional, so an SLO would apply only to a hosted control plane that users depend on.

Proposed if that changes: availability of `GET /health`, and latency of `GET /v1/bundle`. Define them with `burner_practice_record` (practice `slo`), which requires a service, SLI, objective, window and alert threshold.
