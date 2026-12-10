use crate::model::DocLifecycleStatus;
use serde::Serialize;
use std::fs;
use std::path::Path;

/// Marker written by the scaffolder; a stub never satisfies the docs gate.
pub const STUB_MARKER: &str = "<!-- burner:stub -->";

/// The documentation tree, required in full.
pub const REQUIRED_DOCS: &[&str] = &[
    "docs/product/vision.md",
    "docs/product/requirements.md",
    "docs/product/roadmap.md",
    "docs/product/backlog-policy.md",
    "docs/product/acceptance-criteria.md",
    "docs/product/deprecation-policy.md",
    "docs/domain/domain-overview.md",
    "docs/domain/domain-glossary.md",
    "docs/domain/subdomains.md",
    "docs/domain/bounded-contexts.md",
    "docs/domain/context-map.md",
    "docs/domain/aggregates.md",
    "docs/domain/domain-events.md",
    "docs/domain/invariants.md",
    "docs/architecture/system-architecture.md",
    "docs/architecture/architecture-principles.md",
    "docs/architecture/data-model.md",
    "docs/architecture/api-contracts.md",
    "docs/architecture/security-model.md",
    "docs/engineering/trunk-based-development.md",
    "docs/engineering/branching-policy.md",
    "docs/engineering/conventional-commits.md",
    "docs/engineering/pull-request-policy.md",
    "docs/engineering/code-review-policy.md",
    "docs/engineering/code-ownership.md",
    "docs/engineering/tdd-policy.md",
    "docs/engineering/ddd-policy.md",
    "docs/engineering/testing-strategy.md",
    "docs/engineering/mutation-testing.md",
    "docs/engineering/formal-validation.md",
    "docs/engineering/property-based-testing.md",
    "docs/engineering/contract-testing.md",
    "docs/engineering/definition-of-done.md",
    "docs/delivery/ci-policy.md",
    "docs/delivery/cd-policy.md",
    "docs/delivery/release-policy.md",
    "docs/delivery/versioning.md",
    "docs/delivery/changelog-policy.md",
    "docs/delivery/artifact-provenance.md",
    "docs/delivery/sbom-policy.md",
    "docs/delivery/artifact-signing.md",
    "docs/delivery/feature-flags.md",
    "docs/delivery/canary-deployment.md",
    "docs/delivery/progressive-delivery.md",
    "docs/delivery/rollback-policy.md",
    "docs/environments/environment-strategy.md",
    "docs/environments/local.md",
    "docs/environments/development.md",
    "docs/environments/integration.md",
    "docs/environments/staging.md",
    "docs/environments/canary.md",
    "docs/environments/production.md",
    "docs/environments/configuration-policy.md",
    "docs/environments/infrastructure-as-code.md",
    "docs/quality/quality-gates.md",
    "docs/quality/test-matrix.md",
    "docs/quality/validation-evidence.md",
    "docs/quality/security-checklist.md",
    "docs/quality/release-acceptance.md",
    "docs/quality/performance-testing.md",
    "docs/operations/maintenance-policy.md",
    "docs/operations/incident-management.md",
    "docs/operations/disaster-recovery.md",
    "docs/operations/backup-and-restore.md",
    "docs/operations/monitoring-and-alerting.md",
    "docs/operations/slo-policy.md",
    "docs/operations/chaos-engineering.md",
    "docs/operations/dependency-management.md",
    "docs/operations/postmortem-policy.md",
    "docs/templates/adr-template.md",
    "docs/templates/incident-template.md",
    "docs/templates/maintenance-template.md",
    "docs/templates/release-template.md",
    "docs/templates/test-plan-template.md",
    "docs/templates/postmortem-template.md",
    "docs/templates/feature-flag-template.md",
];

const CONVENTIONAL_BRANCH: &str = "burner-conventional-branch";
const CONVENTIONAL_COMMITS: &str = "burner-conventional-commits";
const INTEGRATION_TESTS: &str = "burner-integration-tests";
const INTERNAL_COMMS: &str = "burner-internal-comms";
const LOGGING: &str = "burner-logging";
const ENVIRONMENTS: &str = "burner-environments";

/// Burner skill named in the matching scaffolded document.
const DOC_REFERENCES: &[(&str, &str)] = &[
    ("docs/engineering/branching-policy.md", CONVENTIONAL_BRANCH),
    (
        "docs/engineering/conventional-commits.md",
        CONVENTIONAL_COMMITS,
    ),
    ("docs/engineering/testing-strategy.md", INTEGRATION_TESTS),
    ("docs/delivery/release-policy.md", INTERNAL_COMMS),
    ("docs/templates/release-template.md", INTERNAL_COMMS),
    ("docs/templates/incident-template.md", INTERNAL_COMMS),
    ("docs/operations/postmortem-policy.md", INTERNAL_COMMS),
    ("docs/templates/postmortem-template.md", INTERNAL_COMMS),
    ("docs/operations/monitoring-and-alerting.md", LOGGING),
    ("docs/environments/environment-strategy.md", ENVIRONMENTS),
    ("docs/environments/configuration-policy.md", ENVIRONMENTS),
];

/// Directories that must contain at least one Markdown document matching the prefix.
pub const REQUIRED_COLLECTIONS: &[(&str, &str)] = &[
    ("docs/architecture/decisions", "adr-"),
    ("docs/operations/runbooks", ""),
];

#[derive(Debug, Clone, Serialize)]
pub struct DocsReport {
    pub valid: bool,
    pub required: usize,
    pub present: usize,
    pub missing: Vec<String>,
    pub stubs: Vec<String>,
    pub unlabeled: Vec<String>,
    pub empty_collections: Vec<String>,
}

#[derive(PartialEq, Eq)]
enum DocState {
    Missing,
    Stub,
    Unlabeled,
    Labeled,
}

fn doc_state(root: &Path, rel: &str) -> DocState {
    let Ok(text) = fs::read_to_string(root.join(rel)) else {
        return DocState::Missing;
    };
    if text.contains(STUB_MARKER) {
        return DocState::Stub;
    }
    if DocLifecycleStatus::detect(&text).is_none() {
        return DocState::Unlabeled;
    }
    DocState::Labeled
}

impl DocsReport {
    fn record(&mut self, rel: String, state: DocState) {
        self.present += usize::from(state != DocState::Missing);
        match state {
            DocState::Missing => self.missing.push(rel),
            DocState::Stub => self.stubs.push(rel),
            DocState::Unlabeled => self.unlabeled.push(rel),
            DocState::Labeled => {}
        }
    }
}

pub fn validate(root: &Path) -> DocsReport {
    let collections: Vec<(&str, &str, Vec<String>)> = REQUIRED_COLLECTIONS
        .iter()
        .map(|&(dir, prefix)| (dir, prefix, collection_docs(root, dir, prefix)))
        .collect();
    let empty_collections = collections
        .iter()
        .filter(|(_, _, docs)| docs.is_empty())
        .map(|(dir, prefix, _)| format!("{dir}/{prefix}*.md"))
        .collect();
    let mut report = DocsReport {
        valid: false,
        required: REQUIRED_DOCS.len() + REQUIRED_COLLECTIONS.len(),
        present: 0,
        missing: Vec::new(),
        stubs: Vec::new(),
        unlabeled: Vec::new(),
        empty_collections,
    };
    let required = REQUIRED_DOCS.iter().map(|rel| rel.to_string());
    let collected = collections.into_iter().flat_map(|(_, _, docs)| docs);
    for rel in required.chain(collected) {
        let state = doc_state(root, &rel);
        report.record(rel, state);
    }
    report.valid = report.missing.is_empty()
        && report.stubs.is_empty()
        && report.unlabeled.is_empty()
        && report.empty_collections.is_empty();
    report
}

fn collection_docs(root: &Path, dir: &str, prefix: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(dir)) else {
        return Vec::new();
    };
    let mut out: Vec<String> = entries
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.ends_with(".md") && n.starts_with(prefix))
        .map(|n| format!("{dir}/{n}"))
        .collect();
    out.sort();
    out
}

fn title_for(rel: &str) -> String {
    let stem = rel
        .rsplit('/')
        .next()
        .unwrap_or(rel)
        .trim_end_matches(".md");
    stem.split('-')
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Creates missing documents as labelled stubs. Existing files are never overwritten.
pub fn scaffold(root: &Path) -> std::io::Result<Vec<String>> {
    let examples: Vec<String> = REQUIRED_COLLECTIONS
        .iter()
        .filter(|(dir, prefix)| collection_docs(root, dir, prefix).is_empty())
        .map(|(dir, prefix)| example_doc(dir, prefix))
        .collect();
    let targets = REQUIRED_DOCS.iter().map(|s| s.to_string()).chain(examples);
    let mut created = Vec::new();
    for rel in targets.filter(|rel| !root.join(rel).exists()) {
        write_stub(&root.join(&rel), &rel)?;
        created.push(rel);
    }
    Ok(created)
}

fn example_doc(dir: &str, prefix: &str) -> String {
    if prefix.is_empty() {
        return format!("{dir}/runbook-0001-example.md");
    }
    format!("{dir}/{prefix}0001-example.md")
}

fn write_stub(path: &Path, rel: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut body = format!(
            "{STUB_MARKER}\n# {}\n\nLifecycle status: {}\n\nOwner: unassigned\nReview: required before this document leaves stub state.\n\nRemove the stub marker once the content describes the change.\n",
            title_for(rel),
            DocLifecycleStatus::ProposedFutureArchitecture.label()
        );
    if let Some((_, skill)) = DOC_REFERENCES.iter().find(|(doc, _)| *doc == rel) {
        body.push_str(&format!("\nFollow the `{skill}` skill.\n"));
    }
    fs::write(path, body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_do_not_pass_and_labels_are_required() {
        let dir = std::env::temp_dir().join(format!("burner_docs_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let before = validate(&dir);
        assert!(!before.valid);
        assert_eq!(before.missing.len(), REQUIRED_DOCS.len());
        let created = scaffold(&dir).unwrap();
        assert_eq!(created.len(), REQUIRED_DOCS.len() + 2);
        let branching = fs::read_to_string(dir.join(DOC_REFERENCES[0].0)).unwrap();
        assert!(branching.contains("`burner-conventional-branch` skill"));
        let stubbed = validate(&dir);
        assert!(!stubbed.valid);
        assert_eq!(stubbed.stubs.len(), REQUIRED_DOCS.len() + 2);
        for rel in &created {
            fs::write(
                dir.join(rel),
                "# Doc\n\nLifecycle status: current implementation\n",
            )
            .unwrap();
        }
        assert!(validate(&dir).valid);
        fs::write(dir.join(REQUIRED_DOCS[0]), "# Doc\n").unwrap();
        assert_eq!(validate(&dir).unlabeled, vec![REQUIRED_DOCS[0].to_string()]);
        let _ = fs::remove_dir_all(&dir);
    }
}
