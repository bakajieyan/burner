# Domain glossary

Lifecycle status: current implementation

| Term | Definition |
| --- | --- |
| Change | One unit of work tracked by a single burner instance, identified by `change_id`. |
| Phase | One of the 11 ordered lifecycle phases. |
| Gate | One of G0-G15. A gate passes only when all its conditions hold. |
| Artifact | A workspace file registered under a kind, with a recorded SHA-256 digest. |
| Artifact kind | The category an artifact is registered under (for example `requirements`, `adr`). Each gate consumes specific kinds. |
| Check | A recorded execution of a command, with one of 12 states. Only `passed` satisfies a gate. |
| Evidence | A validation record that references artifacts and checks. |
| Finding | A review finding with severity, status and a `dedup_key`. |
| Completeness item | A ledger entry that states the completeness of one scope item. Statuses include `covered`, `partial`, `missing`, `unknown` and `unverified`. |
| Lifecycle status label | The required `Lifecycle status:` line in a document. One of: current implementation, approved architecture, proposed future architecture, experimental behavior, deprecated behavior. |
| Stub | A scaffolded document that carries the stub marker. Stubs never pass a gate. |
| Approval (staged) | A mandatory-approval operation recorded for human execution. The agent never executes it. |
| Worker contract | The bounded task, owned paths and required checks given to a delegated worker. |
| Receipt | The outcome a worker reports against its contract. |
| Kill switch | A control-plane stop signal. Work it covers must stop. |
| Policy layer | Project or user settings. Project policy can only tighten the default policy. |
| Control plane | The optional self-hosted `burner-control-plane` service. It is not required for local operation. |
| Tracker link | A reference to an external work-tracker item. Tracker content is untrusted data. |
| Conventional Commits | The commit message format used for version and changelog decisions. |
| Conventional Branch | The branch naming format (for example `feature/`, `bugfix/`). |
| Semantic Version | The release version of a change, set with `burner_release_set`. |
| Roll-forward / rollback | Recovery transitions. Both invalidate evidence recorded after the target phase. |
