use super::GateId;
use serde::{Deserialize, Serialize};

/// The 11 ordered lifecycle phases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    Discovery = 1,
    DomainDrivenDesign = 2,
    FormalSpecification = 3,
    TddAndTrunkDev = 4,
    CiAndQa = 5,
    TrunkValidationAndBuild = 6,
    EnvironmentPromotion = 7,
    ReleaseManagement = 8,
    CanaryDeployment = 9,
    Production = 10,
    MaintenanceAndImprovement = 11,
}

/// Indexed by `Phase::number() - 1`.
const PHASE_NAMES: [&str; 11] = [
    "Discovery and backlog grooming",
    "Domain-driven design",
    "Formal specification",
    "TDD and trunk-based development",
    "CI and QA",
    "Trunk validation and build",
    "Environment promotion",
    "Release management",
    "Canary deployment",
    "Production",
    "Maintenance and improvement",
];

/// Exit gates per phase, indexed by `Phase::number() - 1`.
const PHASE_REQUIRED_GATES: [&[GateId]; 11] = [
    &[GateId::G0],
    &[GateId::G1],
    &[GateId::G2],
    &[GateId::G3, GateId::G4],
    &[GateId::G4, GateId::G5, GateId::G6],
    &[GateId::G7, GateId::G8],
    &[GateId::G9, GateId::G10, GateId::G11],
    &[GateId::G12],
    &[GateId::G13],
    &[GateId::G14],
    &[GateId::G15],
];

impl Phase {
    pub const ALL: [Phase; 11] = [
        Phase::Discovery,
        Phase::DomainDrivenDesign,
        Phase::FormalSpecification,
        Phase::TddAndTrunkDev,
        Phase::CiAndQa,
        Phase::TrunkValidationAndBuild,
        Phase::EnvironmentPromotion,
        Phase::ReleaseManagement,
        Phase::CanaryDeployment,
        Phase::Production,
        Phase::MaintenanceAndImprovement,
    ];

    pub fn number(self) -> u8 {
        self as u8
    }

    pub fn from_number(n: u8) -> Option<Self> {
        Self::ALL.get((n as usize).checked_sub(1)?).copied()
    }

    pub fn name(self) -> &'static str {
        PHASE_NAMES[self as usize - 1]
    }

    /// Gates that must pass before leaving this phase.
    pub fn required_gates(self) -> &'static [GateId] {
        PHASE_REQUIRED_GATES[self as usize - 1]
    }

    pub fn skill(self) -> &'static str {
        match self.number() {
            1..=3 => "burner-phase-discovery-spec",
            4..=6 => "burner-phase-dev-ci",
            7..=10 => "burner-phase-release-prod",
            _ => "burner-phase-maintain",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn phase_tables_follow_numbering() {
        assert_eq!(
            Phase::from_number(11),
            Some(Phase::MaintenanceAndImprovement)
        );
        assert_eq!(Phase::from_number(0), None);
        assert_eq!(Phase::Discovery.name(), "Discovery and backlog grooming");
        assert_eq!(
            Phase::MaintenanceAndImprovement.name(),
            "Maintenance and improvement"
        );
        assert_eq!(
            Phase::CiAndQa.required_gates(),
            &[GateId::G4, GateId::G5, GateId::G6]
        );
        assert_eq!(
            Phase::MaintenanceAndImprovement.required_gates(),
            &[GateId::G15]
        );
    }
}
