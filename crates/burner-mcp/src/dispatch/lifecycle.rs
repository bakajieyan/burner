use super::Handler;
use crate::args::{gate_arg, list_arg, opt_str, str_arg};
use crate::shaping::{capped, page};
use crate::state_view::{section_items, state_summary};
use burner_core::{BurnerEngine, Phase, TransitionMode};
use serde_json::{json, Value};

pub const TOOLS: &[(&str, Handler)] = &[
    ("burner_init", init),
    ("burner_next", next),
    ("burner_state_get", state_get),
    ("burner_assumption_record", assumption_record),
    ("burner_release_set", release_set),
    ("burner_gate_evaluate", gate_evaluate),
    ("burner_phase_transition", phase_transition),
];

fn init(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let s = engine.init(
        str_arg(args, "change_id"),
        str_arg(args, "title"),
        list_arg(args, "assumptions"),
    )?;
    Ok(json!({"id": s.change_id, "status": "initialized", "phase": s.current_phase.number()}))
}

fn next(engine: &BurnerEngine, _args: &Value) -> Result<Value, String> {
    let n = engine.next()?;
    Ok(json!({
        "change_id": n.change_id,
        "phase": n.phase,
        "phase_name": n.phase_name,
        "skill": n.skill,
        "completed": n.completed,
        "ready_to_advance": n.ready_to_advance,
        "staged_approvals": n.staged_approvals,
        "control_plane_stale": n.control_plane_stale,
        "gates": n.gates.into_iter().map(|g| json!({"gate": g.gate, "passed": g.passed, "reasons": capped(g.reasons, 8)})).collect::<Vec<_>>(),
    }))
}

fn state_get(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let s = engine.state()?;
    Ok(match opt_str(args, "section") {
        None => state_summary(&s),
        Some(section) => page(section_items(&s, &section)?, args),
    })
}

fn assumption_record(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    Ok(json!({"id": engine.record_assumption(str_arg(args, "text"))?, "status": "recorded"}))
}

fn release_set(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let v = str_arg(args, "version");
    engine.set_release_version(&v)?;
    Ok(json!({"id": v, "status": "set"}))
}

fn gate_evaluate(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let ev = engine.evaluate_gate(gate_arg(args)?)?;
    Ok(json!({
        "gate": ev.gate,
        "passed": ev.passed,
        "reasons": capped(ev.reasons, 10),
        "notes": capped(ev.notes, 5),
        "control_plane_stale": ev.control_plane_stale,
    }))
}

fn phase_transition(engine: &BurnerEngine, args: &Value) -> Result<Value, String> {
    let mode = TransitionMode::parse(&opt_str(args, "mode").unwrap_or_else(|| "forward".into()))
        .ok_or("mode must be forward, rollback, roll_forward or complete")?;
    let target = args["target_phase"]
        .as_u64()
        .map(|n| Phase::from_number(n.min(255) as u8).ok_or("target_phase must be 1-11"))
        .transpose()?;
    let phase = engine.transition(mode, target, &str_arg(args, "reason"))?;
    Ok(
        json!({"id": phase.number(), "status": format!("{mode:?}").to_lowercase(), "phase_name": phase.name()}),
    )
}
