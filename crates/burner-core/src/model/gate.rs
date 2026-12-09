use super::Phase;
use serde::{Deserialize, Serialize};

/// Quality gates G0-G15.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum GateId {
    G0,
    G1,
    G2,
    G3,
    G4,
    G5,
    G6,
    G7,
    G8,
    G9,
    G10,
    G11,
    G12,
    G13,
    G14,
    G15,
}

struct GateSpec {
    description: &'static str,
    /// Artifact kinds from the artifact register that this gate consumes.
    artifact_kinds: &'static [&'static str],
}

/// Indexed by `GateId::index()`.
const GATE_SPECS: [GateSpec; 16] = [
    GateSpec {
        description: "Backlog readiness: approved requirements",
        artifact_kinds: &["requirements", "acceptance-criteria", "risk-register"],
    },
    GateSpec {
        description: "Domain validation: domain model and invariants",
        artifact_kinds: &[
            "domain-model",
            "glossary",
            "context-map",
            "invariants",
            "adr",
        ],
    },
    GateSpec {
        description: "Specification: contracts and verification plan",
        artifact_kinds: &[
            "system-contracts",
            "state-machines",
            "event-taxonomy",
            "json-schemas",
            "test-matrix",
            "verification-plan",
        ],
    },
    GateSpec {
        description: "Local validation: local test results",
        artifact_kinds: &["commits", "source-and-tests", "documentation-changes"],
    },
    GateSpec {
        description: "PR validation: CI reports and review",
        artifact_kinds: &["pull-request", "ci-report", "review-findings"],
    },
    GateSpec {
        description: "Mutation validation: mutation report",
        artifact_kinds: &["test-report", "mutation-report"],
    },
    GateSpec {
        description: "Formal validation: proof/model-checking results where required",
        artifact_kinds: &[
            "security-report",
            "validation-evidence",
            "formal-validation-report",
        ],
    },
    GateSpec {
        description: "Trunk validation: main regression",
        artifact_kinds: &["main-regression-report", "build-record"],
    },
    GateSpec {
        description: "Artifact validation: digest, SBOM, provenance, signature",
        artifact_kinds: &[
            "immutable-artifact",
            "artifact-digest",
            "sbom",
            "provenance",
            "signature",
        ],
    },
    GateSpec {
        description: "Development validation: deployment smoke tests",
        artifact_kinds: &["deployment-record"],
    },
    GateSpec {
        description: "Integration validation: contract and integration evidence",
        artifact_kinds: &["migration-report", "integration-evidence"],
    },
    GateSpec {
        description: "Staging validation: acceptance, performance, security",
        artifact_kinds: &[
            "performance-report",
            "security-scan-report",
            "backup-restore-record",
            "acceptance-evidence",
        ],
    },
    GateSpec {
        description: "Release validation: version and artifact association",
        artifact_kinds: &[
            "changelog",
            "git-tag",
            "release-notes",
            "artifact-tag-association",
        ],
    },
    GateSpec {
        description: "Canary validation: progressive rollout evidence",
        artifact_kinds: &[
            "canary-deployment-record",
            "health-report",
            "rollout-decision",
            "rollback-record",
        ],
    },
    GateSpec {
        description: "Production validation: smoke tests and SLOs",
        artifact_kinds: &[
            "kill-switch-check",
            "production-deployment-record",
            "smoke-test-evidence",
            "monitoring-dashboards",
            "release-verification",
        ],
    },
    GateSpec {
        description: "Maintenance validation: recovery and maintenance report",
        artifact_kinds: &[
            "maintenance-record",
            "runbook",
            "improvement-backlog",
            "knowledge-entry",
        ],
    },
];

impl GateId {
    pub const ALL: [GateId; 16] = [
        GateId::G0,
        GateId::G1,
        GateId::G2,
        GateId::G3,
        GateId::G4,
        GateId::G5,
        GateId::G6,
        GateId::G7,
        GateId::G8,
        GateId::G9,
        GateId::G10,
        GateId::G11,
        GateId::G12,
        GateId::G13,
        GateId::G14,
        GateId::G15,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn as_str(self) -> &'static str {
        [
            "G0", "G1", "G2", "G3", "G4", "G5", "G6", "G7", "G8", "G9", "G10", "G11", "G12", "G13",
            "G14", "G15",
        ][self.index()]
    }

    pub fn parse(s: &str) -> Option<Self> {
        let n: usize = s
            .trim()
            .to_ascii_uppercase()
            .strip_prefix('G')?
            .parse()
            .ok()?;
        Self::ALL.get(n).copied()
    }

    /// The first phase whose exit requires this gate.
    pub fn phase(self) -> Phase {
        *Phase::ALL
            .iter()
            .find(|p| p.required_gates().contains(&self))
            .expect("every gate belongs to a phase")
    }

    pub fn description(self) -> &'static str {
        GATE_SPECS[self.index()].description
    }

    /// Artifact kinds from the artifact register that this gate consumes.
    pub fn required_artifact_kinds(self) -> &'static [&'static str] {
        GATE_SPECS[self.index()].artifact_kinds
    }

    /// Gates whose required evidence is executed results, so at least one check must pass.
    pub fn requires_executed_check(self) -> bool {
        !matches!(self, Self::G0 | Self::G1 | Self::G2 | Self::G12 | Self::G15)
    }

    /// The full docs tree is validated with documentation changes and at release.
    pub fn requires_docs_tree(self) -> bool {
        matches!(self, Self::G3 | Self::G12)
    }

    pub fn requires_completeness_ledger(self) -> bool {
        matches!(self, Self::G0 | Self::G12 | Self::G15)
    }

    /// Promotion and release gates frozen by an organization kill switch.
    pub fn is_promotion_gate(self) -> bool {
        self.index() >= GateId::G8.index() && self.index() <= GateId::G14.index()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_and_phase_tables_are_consistent() {
        for g in GateId::ALL {
            assert_eq!(GateId::parse(g.as_str()), Some(g));
            assert!(!g.required_artifact_kinds().is_empty());
            let _ = g.phase();
        }
        assert_eq!(GateId::G4.phase(), Phase::TddAndTrunkDev);
        assert_eq!(GateId::parse("g16"), None);
    }

    #[test]
    fn gate_specs_follow_gate_order() {
        assert_eq!(
            GateId::G0.description(),
            "Backlog readiness: approved requirements"
        );
        assert_eq!(GateId::G9.required_artifact_kinds(), &["deployment-record"]);
        assert_eq!(
            GateId::G15.description(),
            "Maintenance validation: recovery and maintenance report"
        );
    }
}
