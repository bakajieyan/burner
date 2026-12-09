# Quality gates

Lifecycle status: current implementation

Burner has 16 gates, G0 to G15. Each phase exits when its gates pass (`docs/architecture/state-machines.md`).

| Phase | Name | Exit gates |
| --- | --- | --- |
| 1 | Discovery and backlog grooming | G0 |
| 2 | Domain-driven design | G1 |
| 3 | Formal specification | G2 |
| 4 | TDD and trunk-based development | G3, G4 |
| 5 | CI and QA | G4, G5, G6 |
| 6 | Trunk validation and build | G7, G8 |
| 7 | Environment promotion | G9, G10, G11 |
| 8 | Release management | G12 |
| 9 | Canary deployment | G13 |
| 10 | Production | G14 |
| 11 | Maintenance and improvement | G15 |

What each gate needs is in `crates/burner-core/src/model/gate.rs`: artifact kinds, whether an executed check is required, whether the docs tree and completeness ledger must be complete. Gates never pass on a stub document, a `not_executed` check, or an unresolved blocking finding.
