mod common;

use common::{workspace, Client};
use serde_json::json;
use std::fs;

#[test]
fn commit_lint_checks_branch_names() {
    let root = workspace("conventions");
    let mut c = Client::start(&root);
    c.ok(
        "burner_init",
        json!({"change_id": "chg-cv", "title": "Conventions"}),
    );
    let good = c.ok(
        "burner_commit_lint",
        json!({"branch": "feature/add-login-page"}),
    );
    assert_eq!(good["branch"]["status"], "passed", "{good}");
    let bad = c.ok("burner_commit_lint", json!({"branch": "Feature/Add_Login"}));
    assert_eq!(bad["branch"]["status"], "failed", "{bad}");
    assert_ne!(
        bad["commits"]["status"], "passed",
        "a temp dir without git history cannot pass"
    );
    let _ = fs::remove_dir_all(&root);
}
