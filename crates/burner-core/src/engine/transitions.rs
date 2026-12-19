use super::{active_kill_switches, control_plane_stale, non_empty, BurnerEngine, Result};
use crate::model::*;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct GateBrief {
    pub gate: GateId,
    pub passed: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct NextStep {
    pub change_id: String,
    pub phase: u8,
    pub phase_name: &'static str,
    pub skill: &'static str,
    pub completed: bool,
    pub gates: Vec<GateBrief>,
    pub ready_to_advance: bool,
    pub staged_approvals: usize,
    pub control_plane_stale: bool,
}

/// Forward and complete moves are strictly sequential.
fn forward_target(current: Phase, mode: TransitionMode, target: Option<Phase>) -> Result<Phase> {
    let to = match mode {
        TransitionMode::Complete => current,
        _ => {
            Phase::from_number(current.number() + 1).ok_or("Phase 11 is last; use mode=complete")?
        }
    };
    if mode == TransitionMode::Complete && current != Phase::MaintenanceAndImprovement {
        return Err("only Phase 11 can complete a change".into());
    }
    if target.is_some_and(|t| t != to) {
        return Err(format!(
            "strict sequential transition: Phase {} can only advance to Phase {}",
            current.number(),
            to.number()
        ));
    }
    Ok(to)
}

/// Rollback and roll-forward; later gates, artifacts and checks are invalidated.
fn rewind(
    s: &mut BurnerState,
    mode: TransitionMode,
    target: Option<Phase>,
    reason: &str,
) -> Result<Phase> {
    non_empty("reason", reason)?;
    let current = s.current_phase;
    let to = match mode {
        TransitionMode::RollForward if current.number() < Phase::EnvironmentPromotion.number() => {
            return Err("roll-forward applies once a build has been promoted (Phase 7+)".into())
        }
        TransitionMode::RollForward => Phase::TddAndTrunkDev,
        _ => target.ok_or("rollback requires target_phase")?,
    };
    if to.number() >= current.number() {
        return Err("rollback target must be an earlier phase".into());
    }
    let marker = format!("{mode:?}-{}", s.transitions.len() + 1).to_lowercase();
    let invalidated: std::collections::HashSet<GateId> = GateId::ALL
        .into_iter()
        .filter(|g| g.phase() >= to)
        .collect();
    for g in &invalidated {
        s.gate_evaluations.remove(g.as_str());
    }
    for a in s
        .artifacts
        .values_mut()
        .filter(|a| invalidated.contains(&a.gate) && a.superseded_by.is_none())
    {
        a.superseded_by = Some(marker.clone());
    }
    for c in s
        .checks
        .values_mut()
        .filter(|c| invalidated.contains(&c.gate) && c.superseded_by.is_none())
    {
        c.superseded_by = Some(marker.clone());
    }
    Ok(to)
}

impl BurnerEngine {
    /// Leaving a phase requires its gates to pass; the organization kill switch freezes promotion.
    fn advance(
        &self,
        s: &mut BurnerState,
        mode: TransitionMode,
        target: Option<Phase>,
    ) -> Result<Phase> {
        let current = s.current_phase;
        let to = forward_target(current, mode, target)?;
        let promoting = (7..=10).contains(&to.number()) && mode == TransitionMode::Forward;
        let org_freeze = active_kill_switches(s)
            .into_iter()
            .find(|k| k.scope == KillSwitchScope::Org);
        if let Some(ks) = org_freeze.filter(|_| promoting) {
            return Err(format!(
                "organization kill switch {} freezes promotion",
                ks.id
            ));
        }
        let evals: Vec<GateEvaluation> = current
            .required_gates()
            .iter()
            .map(|&gate| self.compute_gate(s, gate))
            .collect();
        let failures: Vec<String> = evals
            .iter()
            .filter(|eval| !eval.passed)
            .map(|eval| format!("{}: {}", eval.gate.as_str(), eval.reasons.join("; ")))
            .collect();
        let persisted = evals
            .into_iter()
            .map(|eval| (eval.gate.as_str().into(), eval));
        s.gate_evaluations.extend(persisted);
        if !failures.is_empty() {
            return Err(format!(
                "cannot leave Phase {}: {}",
                current.number(),
                failures.join(" | ")
            ));
        }
        if mode == TransitionMode::Complete {
            s.completed = true;
        }
        Ok(to)
    }

    /// Forward moves one phase after its gates pass; rollback and roll-forward need a reason.
    pub fn transition(
        &self,
        mode: TransitionMode,
        target: Option<Phase>,
        reason: &str,
    ) -> Result<Phase> {
        let result = self.mutate("phase_transition", |s, now| {
            if s.completed {
                return Err(format!(
                    "change {} is complete; start a new change",
                    s.change_id
                ));
            }
            let current = s.current_phase;
            let to = match mode {
                TransitionMode::Forward | TransitionMode::Complete => {
                    self.advance(s, mode, target)?
                }
                TransitionMode::Rollback | TransitionMode::RollForward => {
                    rewind(s, mode, target, reason)?
                }
            };
            s.current_phase = to;
            s.transitions.push(PhaseTransition {
                from: current,
                to,
                mode,
                reason: reason.into(),
                at: now.into(),
            });
            Ok((
                to,
                format!("Phase {} -> {} ({mode:?})", current.number(), to.number()),
            ))
        });
        if let Err(err) = &result {
            self.guard("phase_transition", None, err);
        }
        result
    }

    /// Auto-identifies where the change stands and what the current phase still needs.
    pub fn next(&self) -> Result<NextStep> {
        let state = self.state()?;
        let gates: Vec<GateBrief> = state
            .current_phase
            .required_gates()
            .iter()
            .map(|&g| {
                let eval = self.compute_gate(&state, g);
                GateBrief {
                    gate: g,
                    passed: eval.passed,
                    reasons: eval.reasons,
                }
            })
            .collect();
        Ok(NextStep {
            change_id: state.change_id.clone(),
            phase: state.current_phase.number(),
            phase_name: state.current_phase.name(),
            skill: state.current_phase.skill(),
            completed: state.completed,
            ready_to_advance: !state.completed && gates.iter().all(|g| g.passed),
            gates,
            staged_approvals: state
                .approvals
                .values()
                .filter(|a| a.decision == ApprovalDecision::Approved)
                .count(),
            control_plane_stale: control_plane_stale(&state),
        })
    }
}
