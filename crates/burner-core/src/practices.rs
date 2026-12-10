//! Required fields for engineering-practice records (feature flags, dependencies,
//! contracts, SLOs, disaster recovery, chaos, deprecation, analytics, modernization,
//! retirement, canonical JSON, environments).

use serde_json::{Map, Value};

pub const FEATURE_FLAG: &str = "feature-flag";
pub const DEPENDENCY: &str = "dependency";
pub const CONTRACT: &str = "contract";
pub const SLO: &str = "slo";
pub const DISASTER_RECOVERY: &str = "disaster-recovery";
pub const CHAOS_EXPERIMENT: &str = "chaos-experiment";
pub const DEPRECATION: &str = "deprecation";
pub const ANALYTICS: &str = "analytics";
pub const MODERNIZATION: &str = "modernization";
pub const RETIREMENT: &str = "retirement";
pub const CANONICAL_JSON: &str = "canonical-json";
pub const ENVIRONMENT: &str = "environment";

pub const FEATURE_FLAG_LIFECYCLE: &[&str] = &[
    "created",
    "disabled",
    "internal-testing",
    "limited-rollout",
    "full-rollout",
    "flag-removal",
];

pub const DEPRECATION_LIFECYCLE: &[&str] = &[
    "active",
    "deprecation-announced",
    "compatibility-period",
    "replacement-available",
    "usage-monitored",
    "removal-approved",
    "removed",
];

pub const DEPENDENCY_PROCESS: &[&str] = &[
    "detected",
    "advisories-evaluated",
    "compatibility-checked",
    "update-pr",
    "tests-and-scans",
    "license-reviewed",
    "merged",
    "deployed",
];

struct PracticeSpec {
    practice: &'static str,
    title: &'static str,
    keys: &'static [&'static str],
}

const PRACTICE_SPECS: &[PracticeSpec] = &[
    PracticeSpec {
        practice: FEATURE_FLAG,
        title: "Feature flags",
        keys: &[
            "flag_id",
            "purpose",
            "owner",
            "default_state",
            "targeting_rules",
            "environments",
            "expires_at",
            "removal_task",
            "lifecycle",
        ],
    },
    PracticeSpec {
        practice: DEPENDENCY,
        title: "Dependency management",
        keys: &[
            "dependency",
            "version",
            "direct",
            "vulnerability_severity",
            "license",
            "pinned",
            "lockfile_integrity",
            "stage",
        ],
    },
    PracticeSpec {
        practice: CONTRACT,
        title: "Contract testing",
        keys: &[
            "consumer",
            "provider",
            "contract",
            "request_schema",
            "response_schema",
            "required_fields",
            "optional_fields",
            "error_responses",
            "version_compatibility",
            "backward_compatible",
        ],
    },
    PracticeSpec {
        practice: SLO,
        title: "SLOs and error budgets",
        keys: &[
            "service",
            "sli",
            "objective",
            "window",
            "alert_threshold",
            "error_budget_remaining",
        ],
    },
    PracticeSpec {
        practice: DISASTER_RECOVERY,
        title: "Disaster recovery",
        keys: &[
            "rto",
            "rpo",
            "backup_frequency",
            "backup_retention",
            "geographic_separation",
            "restore_verified_at",
            "database_recovery",
            "infrastructure_reconstruction",
            "incident_responsibilities",
        ],
    },
    PracticeSpec {
        practice: CHAOS_EXPERIMENT,
        title: "Chaos engineering",
        keys: &[
            "experiment",
            "hypothesis",
            "blast_radius",
            "abort_conditions",
            "expected_recovery",
            "result",
        ],
    },
    PracticeSpec {
        practice: DEPRECATION,
        title: "Deprecation policy",
        keys: &[
            "subject",
            "stage",
            "announced_at",
            "compatibility_period",
            "replacement",
            "removal_release",
            "migration_instructions",
        ],
    },
    PracticeSpec {
        practice: ANALYTICS,
        title: "Analytics and measurement",
        keys: &["kind", "name", "owner", "consent", "retention"],
    },
    PracticeSpec {
        practice: RETIREMENT,
        title: "System retirement",
        keys: &[
            "system",
            "data_export",
            "archival",
            "verified_deletion",
            "access_revocation",
            "traffic_drainage",
            "dependency_notification",
            "infrastructure_teardown",
        ],
    },
    PracticeSpec {
        practice: MODERNIZATION,
        title: "Modernization",
        keys: &[
            "system",
            "compatibility_analysis",
            "migration_plan",
            "regression_verification",
            "rollback_path",
        ],
    },
    PracticeSpec {
        practice: CANONICAL_JSON,
        title: "JSON-canonical artifacts",
        keys: &["definition_path", "schema_path", "validation_check_id"],
    },
    PracticeSpec {
        practice: ENVIRONMENT,
        title: "Environment strategy",
        keys: crate::environments::KEYS,
    },
];

/// Returns `(title, required payload keys)`.
pub fn practice_spec(practice: &str) -> Option<(&'static str, &'static [&'static str])> {
    PRACTICE_SPECS
        .iter()
        .find(|s| s.practice == practice)
        .map(|s| (s.title, s.keys))
}

pub fn practice_names() -> Vec<&'static str> {
    PRACTICE_SPECS.iter().map(|s| s.practice).collect()
}

fn stage_problem(
    obj: &Map<String, Value>,
    title: &str,
    field: &str,
    allowed: &[&str],
) -> Option<String> {
    let v = obj.get(field).and_then(Value::as_str)?;
    (!allowed.contains(&v))
        .then(|| format!("{title}: {field} must be one of {}", allowed.join(", ")))
}

/// Validates a practice payload; returns the list of problems.
pub fn validate(practice: &str, payload: &Value) -> Result<Vec<String>, String> {
    let Some((title, keys)) = practice_spec(practice) else {
        return Err(format!(
            "unknown practice {practice}; expected one of {}",
            practice_names().join(", ")
        ));
    };
    let Some(obj) = payload.as_object() else {
        return Ok(vec![format!("{title}: payload must be an object")]);
    };
    let mut problems: Vec<String> = keys
        .iter()
        .filter(|k| {
            obj.get(**k)
                .is_none_or(|v| v.is_null() || v.as_str().is_some_and(|s| s.trim().is_empty()))
        })
        .map(|k| format!("{title}: missing {k}"))
        .collect();
    let practice_problem = match practice {
        FEATURE_FLAG => stage_problem(obj, title, "lifecycle", FEATURE_FLAG_LIFECYCLE),
        DEPENDENCY => stage_problem(obj, title, "stage", DEPENDENCY_PROCESS),
        DEPRECATION => stage_problem(obj, title, "stage", DEPRECATION_LIFECYCLE),
        SLO if obj
            .get("error_budget_remaining")
            .is_some_and(|v| !v.is_number()) =>
        {
            Some(format!("{title}: error_budget_remaining must be a number"))
        }
        _ => None,
    };
    problems.extend(practice_problem);
    if practice == ENVIRONMENT {
        problems.extend(crate::environments::problems(obj));
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn requires_fields() {
        assert!(validate("approvals", &json!({})).is_err());
        let problems = validate(
            CHAOS_EXPERIMENT,
            &json!({"hypothesis": "db down tolerated"}),
        )
        .unwrap();
        assert_eq!(problems.len(), 5);
        let flag = json!({
            "flag_id": "f", "purpose": "p", "owner": "o", "default_state": "off",
            "targeting_rules": [], "environments": ["dev"], "expires_at": "2027-01-01",
            "removal_task": "T-1", "lifecycle": "forever"
        });
        assert_eq!(validate(FEATURE_FLAG, &flag).unwrap().len(), 1);
    }

    #[test]
    fn retirement_and_modernization_are_distinct_practices() {
        assert_eq!(practice_spec(RETIREMENT).unwrap().0, "System retirement");
        assert_eq!(practice_spec(MODERNIZATION).unwrap().0, "Modernization");
        assert_eq!(
            practice_spec(CANONICAL_JSON).unwrap().0,
            "JSON-canonical artifacts"
        );
        assert!(practice_spec("completeness").is_none());
    }
}
