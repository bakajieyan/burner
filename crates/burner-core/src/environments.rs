//! Environment strategy: the environments one immutable artifact is promoted through, the
//! data and deployment mode each allows, and the policies every environment record attests.

use serde_json::{Map, Value};

pub struct EnvironmentSpec {
    pub name: &'static str,
    pub purpose: &'static str,
    pub data: &'static [&'static str],
    pub deployment: &'static str,
}

/// In promotion order. `preview` is ephemeral and outside the promotion path.
pub const ENVIRONMENTS: &[EnvironmentSpec] = &[
    env("local", "Developer workflow", &["synthetic"], "manual"),
    env(
        "development",
        "Early shared testing",
        &["synthetic"],
        "automated",
    ),
    env(
        "integration",
        "Cross-service verification",
        &["synthetic"],
        "automated",
    ),
    env(
        "staging",
        "Production-like acceptance",
        &["synthetic", "anonymized"],
        "automated",
    ),
    env(
        "canary",
        "Limited production exposure",
        &["production"],
        "controlled",
    ),
    env(
        "production",
        "Live operation",
        &["production"],
        "approved-automated",
    ),
    env(
        "preview",
        "Ephemeral pull request preview",
        &["synthetic"],
        "automated",
    ),
];

const fn env(
    name: &'static str,
    purpose: &'static str,
    data: &'static [&'static str],
    deployment: &'static str,
) -> EnvironmentSpec {
    EnvironmentSpec {
        name,
        purpose,
        data,
        deployment,
    }
}

/// Every environment record attests each of these as true before a gate accepts it.
pub const POLICIES: &[&str] = &[
    "infrastructure_as_code",
    "scoped_secrets",
    "separate_permissions",
    "configuration_validated",
    "database_isolated",
    "network_isolated",
    "observability",
];

pub const DRIFT_STATES: &[&str] = &["none", "detected", "reconciled"];

/// Required payload keys of an `environment` practice record.
pub const KEYS: &[&str] = &[
    "environment",
    "artifact_digest",
    "data",
    "deployment",
    "policies",
    "drift",
];

pub fn spec(name: &str) -> Option<&'static EnvironmentSpec> {
    ENVIRONMENTS.iter().find(|e| e.name == name)
}

/// The environments that must hold the artifact before `name`, in promotion order.
pub fn predecessors(name: &str) -> Vec<&'static str> {
    let promoted = ENVIRONMENTS
        .iter()
        .filter(|e| e.name != "local" && e.name != "preview");
    promoted
        .map(|e| e.name)
        .take_while(|n| *n != name)
        .collect()
}

/// Structural problems of an environment record; policy values are judged at the gates.
pub fn problems(obj: &Map<String, Value>) -> Vec<String> {
    let text = |k: &str| obj.get(k).and_then(Value::as_str).unwrap_or_default();
    let Some(spec) = spec(text("environment")) else {
        let names: Vec<&str> = ENVIRONMENTS.iter().map(|e| e.name).collect();
        return vec![format!("environment must be one of {}", names.join(", "))];
    };
    let mut out = Vec::new();
    if !spec.data.contains(&text("data")) {
        out.push(format!(
            "{} allows {} data only",
            spec.name,
            spec.data.join(" or ")
        ));
    }
    if text("deployment") != spec.deployment {
        out.push(format!("{} deployments are {}", spec.name, spec.deployment));
    }
    if !DRIFT_STATES.contains(&text("drift")) {
        out.push(format!("drift must be one of {}", DRIFT_STATES.join(", ")));
    }
    let policies = obj.get("policies").and_then(Value::as_object);
    let unset = POLICIES
        .iter()
        .filter(|p| !policies.is_some_and(|m| m.get(**p).is_some_and(Value::is_boolean)));
    out.extend(unset.map(|p| format!("policies.{p} must be true or false")));
    if spec.name == "preview" && text("teardown").trim().is_empty() {
        out.push("preview environments need an automated teardown".into());
    }
    out
}

/// Why a structurally valid record cannot support promotion, if it cannot.
pub fn blockers(payload: &Value) -> Vec<String> {
    let name = payload["environment"].as_str().unwrap_or("environment");
    let mut out: Vec<String> = POLICIES
        .iter()
        .filter(|p| payload["policies"][**p] != Value::Bool(true))
        .map(|p| format!("{name}: policy {p} is not in place"))
        .collect();
    if payload["drift"] == "detected" {
        out.push(format!(
            "{name}: drift detected; investigate and reconcile before promotion"
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn record(environment: &str, data: &str, deployment: &str) -> Value {
        let policies: Map<String, Value> = POLICIES
            .iter()
            .map(|p| (p.to_string(), json!(true)))
            .collect();
        json!({"environment": environment, "artifact_digest": "abc", "data": data,
               "deployment": deployment, "policies": policies, "drift": "none"})
    }

    #[test]
    fn data_and_deployment_follow_the_strategy() {
        let ok = record("staging", "anonymized", "automated");
        assert!(problems(ok.as_object().unwrap()).is_empty());
        assert!(blockers(&ok).is_empty());
        let leak = record("integration", "production", "automated");
        assert_eq!(problems(leak.as_object().unwrap()).len(), 1);
        let manual = record("production", "production", "manual");
        assert_eq!(problems(manual.as_object().unwrap()).len(), 1);
        let preview = record("preview", "synthetic", "automated");
        assert_eq!(problems(preview.as_object().unwrap()).len(), 1);
    }

    #[test]
    fn drift_and_missing_policies_block() {
        let mut drifted = record("staging", "synthetic", "automated");
        drifted["drift"] = json!("detected");
        drifted["policies"]["network_isolated"] = json!(false);
        assert_eq!(blockers(&drifted).len(), 2);
        assert_eq!(predecessors("staging"), vec!["development", "integration"]);
        assert!(predecessors("development").is_empty());
    }
}
