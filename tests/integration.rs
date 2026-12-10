//! Integration tests for the rdm CLI.

mod common;

use assert_cmd::Command;
use common::*;
use predicates::prelude::*;
use wiremock::ResponseTemplate;

fn get_binary() -> Command {
    Command::cargo_bin("rdm").unwrap()
}

// ============================================================================
// Project Commands
// ============================================================================

#[tokio::test]
async fn test_project_list() {
    let server = start_mock_server().await;
    mock_projects_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("project")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Test Project"));
}

#[tokio::test]
async fn test_project_list_json() {
    let server = start_mock_server().await;
    mock_projects_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .arg("project")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"ok\": true"))
        .stdout(predicate::str::contains("\"name\": \"Test Project\""));
}

#[tokio::test]
async fn test_project_get() {
    let server = start_mock_server().await;
    mock_project_get().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("project")
        .arg("get")
        .args(["--identifier", "test-project"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Test Project"));
}

// ============================================================================
// Issue Commands
// ============================================================================

#[tokio::test]
async fn test_issue_list() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Test Issue"))
        .stdout(predicate::str::contains("123"));
}

#[tokio::test]
async fn test_issue_list_json() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .arg("issue")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"ok\": true"))
        .stdout(predicate::str::contains("\"subject\": \"Test Issue\""));
}

#[tokio::test]
async fn test_issue_get() {
    let server = start_mock_server().await;
    mock_issue_get().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("get")
        .args(["--id", "123"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Test Issue"))
        .stdout(predicate::str::contains("#123"));
}

#[tokio::test]
async fn test_issue_list_query_id_project_scoped() {
    // A --query-id with --project must route through /projects/{id}/issues.json.
    let server = start_mock_server().await;
    mock_project_issues_query().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("list")
        .args(["--query-id", "5", "--project", "10"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Test Issue"));
}

#[tokio::test]
async fn test_issue_get_shows_target_version() {
    let server = start_mock_server().await;
    mock_issue_get().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("get")
        .args(["--id", "123"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Target Version"))
        .stdout(predicate::str::contains("Milestone 1 (#116)"));
}

#[tokio::test]
async fn test_issue_get_json_includes_fixed_version() {
    let server = start_mock_server().await;
    mock_issue_get().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .arg("issue")
        .arg("get")
        .args(["--id", "123"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"fixed_version\""))
        .stdout(predicate::str::contains("\"name\": \"Milestone 1\""));
}

#[tokio::test]
async fn test_issue_list_version_filter_by_name_and_id() {
    // Names resolve via the project's versions, mix with IDs, and join with `|`.
    let server = start_mock_server().await;
    mock_versions_list().mount(&server).await;
    mock_project_issues_by_version().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("list")
        .args(["--project", "10", "--version", "milestone 1,117"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Target Version"))
        .stdout(predicate::str::contains("Milestone 1"));
}

#[tokio::test]
async fn test_issue_list_version_name_requires_project() {
    let server = start_mock_server().await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("list")
        .args(["--version", "Milestone 1"]);

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("without a project"));
}

#[tokio::test]
async fn test_issue_list_version_unknown_name() {
    let server = start_mock_server().await;
    mock_versions_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("list")
        .args(["--project", "10", "--version", "Milestone 9"]);

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Milestone 9"));
}

#[tokio::test]
async fn test_issue_update_version_by_name() {
    // A name resolves within the issue's project, then is sent as fixed_version_id.
    let server = start_mock_server().await;
    mock_issue_get().mount(&server).await;
    mock_versions_list().mount(&server).await;
    mock_issue_update_version(117).mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("update")
        .args(["--id", "123", "--version", "Milestone 2"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

#[tokio::test]
async fn test_issue_update_version_by_id() {
    let server = start_mock_server().await;
    mock_issue_update_version(116).mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("issue")
        .arg("update")
        .args(["--id", "123", "--version", "116"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

// ============================================================================
// Version Commands
// ============================================================================

#[tokio::test]
async fn test_version_list() {
    let server = start_mock_server().await;
    mock_versions_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("version")
        .arg("list")
        .args(["--project", "10"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Milestone 1"))
        .stdout(predicate::str::contains("Milestone 2"))
        .stdout(predicate::str::contains("116"))
        .stdout(predicate::str::contains("2024-03-01"))
        .stdout(predicate::str::contains("closed"));
}

// ============================================================================
// Query Commands
// ============================================================================

#[tokio::test]
async fn test_query_list() {
    let server = start_mock_server().await;
    mock_queries_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("query")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Global Query"))
        .stdout(predicate::str::contains("Project Query"))
        .stdout(predicate::str::contains("global"))
        .stdout(predicate::str::contains("project 10"));
}

#[tokio::test]
async fn test_query_list_type_time_json() {
    let server = start_mock_server().await;
    mock_queries_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .arg("query")
        .arg("list")
        .args(["--type", "time"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"ok\": true"))
        .stdout(predicate::str::contains("\"name\": \"Global Query\""));
}

// ============================================================================
// Time Entry Commands
// ============================================================================

#[tokio::test]
async fn test_time_list() {
    let server = start_mock_server().await;
    mock_time_entries_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("time")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("456"))
        .stdout(predicate::str::contains("2.50"))
        .stdout(predicate::str::contains("Development"));
}

#[tokio::test]
async fn test_time_list_json() {
    let server = start_mock_server().await;
    mock_time_entries_list().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .arg("time")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("\"ok\": true"))
        .stdout(predicate::str::contains("\"hours\": 2.5"));
}

#[tokio::test]
async fn test_time_list_query_id_project_scoped() {
    // A --query-id with --project must route through /projects/{id}/time_entries.json.
    let server = start_mock_server().await;
    mock_project_time_entries_query().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("time")
        .arg("list")
        .args(["--query-id", "112", "--project", "113"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("456"))
        .stdout(predicate::str::contains("Development"));
}

#[tokio::test]
async fn test_time_get() {
    let server = start_mock_server().await;
    mock_time_entry_get().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("time")
        .arg("get")
        .args(["--id", "456"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Time Entry #456"))
        .stdout(predicate::str::contains("2.50"));
}

#[tokio::test]
async fn test_time_delete() {
    let server = start_mock_server().await;
    mock_time_entry_delete().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("time")
        .arg("delete")
        .args(["--id", "456"]);

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Time Entry Deleted"));
}

#[tokio::test]
async fn test_time_activities_list() {
    let server = start_mock_server().await;
    mock_activities().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("time")
        .arg("activities")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Development"))
        .stdout(predicate::str::contains("Design"))
        .stdout(predicate::str::contains("Testing"));
}

// ============================================================================
// Me Command
// ============================================================================

#[tokio::test]
async fn test_me() {
    let server = start_mock_server().await;
    mock_current_user().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("me");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("testuser"))
        .stdout(predicate::str::contains("Test User"));
}

// ============================================================================
// Ping Command
// ============================================================================

#[tokio::test]
async fn test_ping() {
    let server = start_mock_server().await;
    mock_current_user().mount(&server).await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .arg("ping");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Connection Status"))
        .stdout(predicate::str::contains("ok"));
}

// ============================================================================
// Error Handling
// ============================================================================

#[test]
fn test_missing_credentials() {
    let temp = tempfile::tempdir().unwrap();
    let mut cmd = get_binary();
    cmd.env("RDM_CONFIG_DIR", temp.path())
        .env_remove("REDMINE_URL")
        .env_remove("REDMINE_API_KEY")
        .arg("ping");

    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("No Redmine credentials"));
}

#[test]
fn test_help() {
    let mut cmd = get_binary();
    cmd.arg("--help");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("Agent-first Redmine CLI"))
        .stdout(predicate::str::contains("ping"))
        .stdout(predicate::str::contains("issue"))
        .stdout(predicate::str::contains("time"));
}

#[test]
fn test_version() {
    let mut cmd = get_binary();
    cmd.arg("--version");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("rdm"));
}

// ============================================================================
// Profile Commands
// ============================================================================

#[test]
fn test_profile_list_empty() {
    let temp = tempfile::tempdir().unwrap();
    let mut cmd = get_binary();
    cmd.env("RDM_CONFIG_DIR", temp.path())
        .env_remove("REDMINE_URL")
        .env_remove("REDMINE_API_KEY")
        .arg("profile")
        .arg("list");

    cmd.assert()
        .success()
        .stdout(predicate::str::contains("No profiles"));
}

fn profile_cmd(config_home: &std::path::Path) -> Command {
    let mut cmd = get_binary();
    cmd.env("RDM_CONFIG_DIR", config_home)
        .env_remove("REDMINE_URL")
        .env_remove("REDMINE_API_KEY");
    cmd
}

fn profile_add_args() -> [&'static str; 6] {
    [
        "profile",
        "add",
        "--name",
        "work",
        "--url",
        "https://redmine.example.com",
    ]
}

fn assert_profile_key(config_home: &std::path::Path, expected: &str) {
    profile_cmd(config_home)
        .args(["profile", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("work"));
    // `config show` prints the redacted key of the active profile.
    let redacted = format!("{}...{}", &expected[..4], &expected[expected.len() - 4..]);
    profile_cmd(config_home)
        .arg("config")
        .assert()
        .success()
        .stdout(predicate::str::contains(redacted));
}

#[test]
fn test_profile_add_api_key_from_stdin() {
    let temp = tempfile::tempdir().unwrap();
    profile_cmd(temp.path())
        .args(profile_add_args())
        .arg("--api-key-stdin")
        .write_stdin("stdinkey0123456789\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("Profile Added"));
    assert_profile_key(temp.path(), "stdinkey0123456789");
}

#[test]
fn test_profile_add_api_key_from_env() {
    let temp = tempfile::tempdir().unwrap();
    profile_cmd(temp.path())
        .args(profile_add_args())
        .env("REDMINE_API_KEY", "envkey0123456789")
        .assert()
        .success();
    assert_profile_key(temp.path(), "envkey0123456789");
}

#[test]
fn test_profile_add_global_api_key() {
    let temp = tempfile::tempdir().unwrap();
    profile_cmd(temp.path())
        .args(["--api-key", "globalkey0123456789"])
        .args(profile_add_args())
        .write_stdin("")
        .assert()
        .success();
    assert_profile_key(temp.path(), "globalkey0123456789");
}

#[test]
fn test_profile_add_without_key_non_interactive_fails() {
    let temp = tempfile::tempdir().unwrap();
    profile_cmd(temp.path())
        .args(profile_add_args())
        .write_stdin("")
        .assert()
        .failure()
        .stderr(predicate::str::contains("No API key provided"));
}

#[test]
fn test_profile_add_empty_stdin_key_fails() {
    let temp = tempfile::tempdir().unwrap();
    profile_cmd(temp.path())
        .args(profile_add_args())
        .arg("--api-key-stdin")
        .write_stdin("\n")
        .assert()
        .failure()
        .stderr(predicate::str::contains("must not be empty"));
}

// ============================================================================
// Relations and parent
// ============================================================================

fn rdm(server: &wiremock::MockServer) -> Command {
    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"]);
    cmd
}

fn json_stdout(cmd: &mut Command) -> serde_json::Value {
    let out = cmd.output().expect("run rdm");
    assert!(out.status.success(), "rdm failed: {:?}", out);
    serde_json::from_slice(&out.stdout).expect("json stdout")
}

#[tokio::test]
async fn test_issue_get_json_includes_parent_and_relations() {
    let server = start_mock_server().await;
    mock_issue_get_with_relations().mount(&server).await;

    let json = json_stdout(rdm(&server).args(["--format", "json", "issue", "get", "--id", "123"]));
    let issue = &json["data"];
    assert_eq!(issue["parent"], serde_json::json!({"id": 100}));
    assert_eq!(
        issue["relations"][0],
        serde_json::json!({
            "id": 1, "issue_id": 123, "issue_to_id": 124,
            "relation_type": "blocks", "delay": null
        })
    );
    assert_eq!(issue["relations"][1]["delay"], 2);
}

#[tokio::test]
async fn test_issue_get_markdown_shows_parent_and_relations() {
    let server = start_mock_server().await;
    mock_issue_get_with_relations().mount(&server).await;

    rdm(&server)
        .args(["issue", "get", "--id", "123"])
        .assert()
        .success()
        .stdout(predicate::str::contains("| Parent | #100 |"))
        .stdout(predicate::str::contains("### Relations"))
        .stdout(predicate::str::contains("- blocks #124 (relation #1)"))
        .stdout(predicate::str::contains(
            "- follows #120 (delay 2d) (relation #2)",
        ));
}

#[tokio::test]
async fn test_issue_list_json_omits_parent_and_relations_when_absent() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    let json = json_stdout(rdm(&server).args(["--format", "json", "issue", "list"]));
    let issue = &json["data"]["issues"][0];
    assert!(issue.get("parent").is_none());
    assert!(issue.get("relations").is_none());
}

#[tokio::test]
async fn test_issue_list_include_relations() {
    let server = start_mock_server().await;
    mock_issues_list_with_relations().mount(&server).await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "issue",
        "list",
        "--include-relations",
    ]));
    let issue = &json["data"]["issues"][0];
    assert_eq!(issue["parent"]["id"], 100);
    assert_eq!(issue["relations"].as_array().unwrap().len(), 2);
}

#[tokio::test]
async fn test_issue_relation_list() {
    let server = start_mock_server().await;
    mock_relations_list().mount(&server).await;

    let json = json_stdout(rdm(&server).args([
        "--format", "json", "issue", "relation", "list", "--id", "123",
    ]));
    assert_eq!(json["data"]["issue_id"], 123);
    assert_eq!(json["data"]["relations"][1]["relation_type"], "precedes");

    rdm(&server)
        .args(["issue", "relation", "list", "--id", "123"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Relations for Issue #123 (2)"))
        .stdout(predicate::str::contains("blocked by").not())
        .stdout(predicate::str::contains("follows #120"));
}

#[tokio::test]
async fn test_issue_relation_add() {
    let server = start_mock_server().await;
    mock_relation_create(serde_json::json!({
        "relation": {"issue_to_id": 124, "relation_type": "precedes", "delay": 2}
    }))
    .mount(&server)
    .await;

    let json = json_stdout(rdm(&server).args([
        "--format", "json", "issue", "relation", "add", "--id", "123", "--to", "124", "--type",
        "precedes", "--delay", "2",
    ]));
    assert_eq!(json["data"]["relation"]["id"], 9);
}

#[tokio::test]
async fn test_issue_relation_add_snake_case_type() {
    let server = start_mock_server().await;
    mock_relation_create(serde_json::json!({
        "relation": {"issue_to_id": 124, "relation_type": "copied_to"}
    }))
    .mount(&server)
    .await;

    rdm(&server)
        .args([
            "issue",
            "relation",
            "add",
            "--id",
            "123",
            "--to",
            "124",
            "--type",
            "copied_to",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("Relation Created"));
}

#[tokio::test]
async fn test_issue_relation_add_rejects_unknown_type() {
    let server = start_mock_server().await;
    rdm(&server)
        .args([
            "issue", "relation", "add", "--id", "123", "--to", "124", "--type", "depends",
        ])
        .assert()
        .failure();
}

#[tokio::test]
async fn test_issue_relation_remove() {
    let server = start_mock_server().await;
    mock_relation_delete().mount(&server).await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "issue",
        "relation",
        "remove",
        "--relation-id",
        "9",
    ]));
    assert_eq!(
        json["data"],
        serde_json::json!({"relation_id": 9, "deleted": true})
    );
}

#[tokio::test]
async fn test_issue_update_parent_set() {
    let server = start_mock_server().await;
    mock_issue_update_parent(serde_json::json!(100))
        .mount(&server)
        .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--parent", "100"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

#[tokio::test]
async fn test_issue_update_parent_clear() {
    let server = start_mock_server().await;
    mock_issue_update_parent(serde_json::json!(""))
        .mount(&server)
        .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--parent", "none"])
        .assert()
        .success();
}

#[tokio::test]
async fn test_issue_update_assignee_set() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"assigned_to_id": 5}),
        ResponseTemplate::new(204),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--assigned-to", "5"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

#[tokio::test]
async fn test_issue_update_assignee_clear() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"assigned_to_id": ""}),
        ResponseTemplate::new(204),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--assigned-to", "none"])
        .assert()
        .success();
}

#[tokio::test]
async fn test_issue_update_tracker() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"tracker_id": 2}),
        ResponseTemplate::new(204),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--tracker", "2"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

#[tokio::test]
async fn test_issue_update_tracker_not_enabled() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"tracker_id": 9}),
        ResponseTemplate::new(422)
            .set_body_json(serde_json::json!({"errors": ["Tracker is not included in the list"]})),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--tracker", "9"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Tracker is not included in the list",
        ))
        .stderr(predicate::str::contains(
            "Tracker 9 may not be enabled for this issue's project",
        ));
}

#[tokio::test]
async fn test_issue_create_with_parent() {
    let server = start_mock_server().await;
    mock_issue_create_with_parent(100).mount(&server).await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "issue",
        "create",
        "--project",
        "1",
        "--subject",
        "Child",
        "--parent",
        "100",
    ]));
    assert_eq!(json["data"]["issue"]["parent"]["id"], 100);
}

// ============================================================================
// Dry run (issue #22): a completed dry run exits 0 and sends nothing
// ============================================================================

#[tokio::test]
async fn test_dry_run_issue_update_exits_zero_without_request() {
    let server = start_mock_server().await;

    let out = rdm(&server)
        .args([
            "--dry-run",
            "issue",
            "update",
            "--id",
            "5603",
            "--notes",
            "x",
        ])
        .output()
        .expect("run rdm");

    assert!(out.status.success(), "dry run should exit 0: {:?}", out);
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stdout.contains("DRY RUN: PUT /issues/5603.json (no request sent)"),
        "got:\n{stdout}"
    );
    assert!(stdout.contains("\"notes\": \"x\""), "got:\n{stdout}");
    assert!(!stderr.contains("VALIDATION_ERROR"), "stderr:\n{stderr}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_dry_run_issue_create_json_envelope() {
    let server = start_mock_server().await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "--dry-run",
        "issue",
        "create",
        "--project",
        "1",
        "--subject",
        "Test",
    ]));

    assert_eq!(json["ok"], true);
    assert_eq!(json["data"]["dry_run"], true);
    assert_eq!(json["data"]["method"], "POST");
    assert_eq!(json["data"]["path"], "/issues.json");
    assert_eq!(json["data"]["body"]["issue"]["subject"], "Test");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_dry_run_delete_has_no_body() {
    let server = start_mock_server().await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "--dry-run",
        "time",
        "delete",
        "--id",
        "456",
    ]));

    assert_eq!(json["data"]["method"], "DELETE");
    assert_eq!(json["data"]["path"], "/time_entries/456.json");
    assert!(json["data"].get("body").is_none());
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_dry_run_refusal_is_still_a_validation_error() {
    let server = start_mock_server().await;

    // Read commands that cannot be previewed keep failing with exit code 2.
    rdm(&server)
        .args(["--dry-run", "issue", "get", "--id", "1"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("VALIDATION_ERROR"));
}

fn contains_file(dir: &std::path::Path, name: &str) -> bool {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .any(|e| {
            let p = e.path();
            if p.is_dir() {
                contains_file(&p, name)
            } else {
                p.file_name().is_some_and(|n| n == name)
            }
        })
}

#[tokio::test]
async fn test_dry_run_does_not_cache_empty_activity_list() {
    let server = start_mock_server().await;
    let home = tempfile::tempdir().unwrap();

    // No cached activities: the dry run can't resolve the name (no request is
    // sent), but it must not write an empty cache that breaks later real runs.
    let mut cmd = get_binary();
    cmd.env("APPDATA", home.path())
        .env("LOCALAPPDATA", home.path())
        .env("HOME", home.path())
        .env("XDG_CACHE_HOME", home.path().join("cache"))
        .env("XDG_CONFIG_HOME", home.path().join("config"))
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args([
            "--dry-run",
            "time",
            "create",
            "--issue",
            "1",
            "--hours",
            "1",
            "--activity",
            "Dev",
        ]);
    cmd.assert().code(2);

    assert!(
        !contains_file(home.path(), "activities.json"),
        "dry run must not cache an empty activity list"
    );
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_issue_list_change_polling_filters_reach_query_string() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    rdm(&server)
        .args(["--format", "json", "issue", "list", "--assigned-to", "me"])
        .args([
            "--status",
            "*",
            "--updated-since",
            "2026-12-02T12:00:00+02:00",
        ])
        .args(["--created-since", "2026-11-01", "--watcher", "me"])
        .args([
            "--sort",
            "updated_on:desc",
            "--limit",
            "5",
            "--offset",
            "10",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"Test Issue\""));

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let query: std::collections::HashMap<String, String> =
        requests[0].url.query_pairs().into_owned().collect();
    assert_eq!(query["updated_on"], ">=2026-12-02T10:00:00Z");
    assert_eq!(query["created_on"], ">=2026-11-01");
    assert_eq!(query["watcher_id"], "me");
    assert_eq!(query["sort"], "updated_on:desc");
    assert_eq!(query["assigned_to_id"], "me");
    assert_eq!(query["status_id"], "*");
    assert_eq!(query["limit"], "5");
    assert_eq!(query["offset"], "10");
}

#[tokio::test]
async fn test_issue_list_invalid_updated_since_is_validation_error() {
    let server = start_mock_server().await;

    rdm(&server)
        .args([
            "--format",
            "json",
            "issue",
            "list",
            "--updated-since",
            "yesterday",
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("VALIDATION_ERROR"));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_issue_list_filter_by_ids() {
    // Comma-separated and repeated --id join into issue_id, and closed issues
    // stay visible because status defaults to "*" when IDs are given.
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    rdm(&server)
        .args([
            "--format", "json", "issue", "list", "--id", "5,6", "--id", "7",
        ])
        .assert()
        .success();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let query: std::collections::HashMap<String, String> =
        requests[0].url.query_pairs().into_owned().collect();
    assert_eq!(query["issue_id"], "5,6,7");
    assert_eq!(query["status_id"], "*");
}

#[tokio::test]
async fn test_issue_list_ids_respect_explicit_status() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    rdm(&server)
        .args(["--format", "json", "issue", "list", "--id", "5"])
        .args(["--status", "open"])
        .assert()
        .success();

    let requests = server.received_requests().await.unwrap();
    let query: std::collections::HashMap<String, String> =
        requests[0].url.query_pairs().into_owned().collect();
    assert_eq!(query["status_id"], "open");
}

#[tokio::test]
async fn test_issue_list_search_rejects_ids() {
    let server = start_mock_server().await;

    rdm(&server)
        .args(["issue", "list", "--search", "foo", "--id", "5"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--search cannot be combined"));
}

#[tokio::test]
async fn test_issue_list_search_rejects_change_filters() {
    let server = start_mock_server().await;

    rdm(&server)
        .args(["issue", "list", "--search", "foo", "--sort", "id"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--search cannot be combined"));
}

#[tokio::test]
async fn test_status_list_json() {
    use wiremock::matchers::{header, method, path};
    let server = start_mock_server().await;
    wiremock::Mock::given(method("GET"))
        .and(path("/issue_statuses.json"))
        .and(header("X-Redmine-API-Key", "test-api-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "issue_statuses": [
                {"id": 1, "name": "New", "is_closed": false},
                {"id": 25, "name": "Ready for QA"},
                {"id": 5, "name": "Closed", "is_closed": true}
            ]
        })))
        .mount(&server)
        .await;

    let json = json_stdout(rdm(&server).args(["--format", "json", "status", "list"]));
    assert_eq!(json["ok"], true);
    let statuses = json["data"]["issue_statuses"].as_array().unwrap();
    assert_eq!(statuses.len(), 3);
    assert_eq!(statuses[1]["id"], 25);
    assert_eq!(statuses[1]["name"], "Ready for QA");
    assert_eq!(statuses[1]["is_closed"], false);
    assert_eq!(statuses[2]["is_closed"], true);
}

#[tokio::test]
async fn test_status_list_markdown() {
    use wiremock::matchers::{method, path};
    let server = start_mock_server().await;
    wiremock::Mock::given(method("GET"))
        .and(path("/issue_statuses.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "issue_statuses": [{"id": 25, "name": "Ready for QA", "is_closed": false}]
        })))
        .mount(&server)
        .await;

    rdm(&server)
        .args(["status", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Ready for QA"))
        .stdout(predicate::str::contains("Closed"))
        .stdout(predicate::str::contains("25"));
}

#[tokio::test]
async fn test_tracker_and_priority_list_json() {
    use wiremock::matchers::{method, path};
    let server = start_mock_server().await;
    wiremock::Mock::given(method("GET"))
        .and(path("/trackers.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "trackers": [{"id": 1, "name": "Bug", "default_status": {"id": 1, "name": "New"}}]
        })))
        .mount(&server)
        .await;
    wiremock::Mock::given(method("GET"))
        .and(path("/enumerations/issue_priorities.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "issue_priorities": [{"id": 2, "name": "Normal", "is_default": true, "active": true}]
        })))
        .mount(&server)
        .await;

    let json = json_stdout(rdm(&server).args(["--format", "json", "tracker", "list"]));
    assert_eq!(json["data"]["trackers"][0]["name"], "Bug");
    assert_eq!(json["data"]["trackers"][0]["default_status"]["name"], "New");

    let json = json_stdout(rdm(&server).args(["--format", "json", "priority", "list"]));
    assert_eq!(json["data"]["issue_priorities"][0]["name"], "Normal");
    assert_eq!(json["data"]["issue_priorities"][0]["is_default"], true);
}

#[tokio::test]
async fn test_status_list_dry_run_sends_nothing() {
    let server = start_mock_server().await;
    let out = rdm(&server)
        .args(["--format", "json", "--dry-run", "status", "list"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out);
    assert!(server.received_requests().await.unwrap().is_empty());
}

// === Issue dates, parent filter, closed_on (#40, #41, #42) ===

#[tokio::test]
async fn test_issue_update_sets_and_clears_dates() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"start_date": "", "due_date": "2026-11-18"}),
        ResponseTemplate::new(204),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123"])
        .args(["--start-date", "none", "--due-date", "2026-11-18"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Issue #123 has been updated"));
}

#[tokio::test]
async fn test_issue_update_invalid_date_sends_nothing() {
    let server = start_mock_server().await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--due-date", "18/11/2026"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("YYYY-MM-DD"));
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_issue_update_dates_dry_run() {
    let server = start_mock_server().await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "--dry-run",
        "issue",
        "update",
        "--id",
        "123",
        "--due-date",
        "none",
    ]));
    assert_eq!(json["data"]["dry_run"], true);
    assert_eq!(json["data"]["body"]["issue"]["due_date"], "");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_issue_update_date_refusal_is_reported() {
    let server = start_mock_server().await;
    mock_issue_update(
        serde_json::json!({"due_date": "2026-10-01"}),
        ResponseTemplate::new(422).set_body_json(serde_json::json!({
            "errors": ["Due date must be greater than start date"]
        })),
    )
    .mount(&server)
    .await;

    rdm(&server)
        .args(["issue", "update", "--id", "123", "--due-date", "2026-10-01"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "Due date must be greater than start date",
        ));
}

#[tokio::test]
async fn test_issue_list_parent_and_closed_since_reach_query_string() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    rdm(&server)
        .args(["--format", "json", "issue", "list", "--parent", "6522"])
        .args(["--status", "*", "--closed-since", "2026-11-01"])
        .assert()
        .success();

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    let query: std::collections::HashMap<String, String> =
        requests[0].url.query_pairs().into_owned().collect();
    assert_eq!(query["parent_id"], "6522");
    assert_eq!(query["status_id"], "*");
    assert_eq!(query["closed_on"], ">=2026-11-01");
}

#[tokio::test]
async fn test_issue_list_parent_keeps_default_status() {
    let server = start_mock_server().await;
    mock_issues_list().mount(&server).await;

    rdm(&server)
        .args(["--format", "json", "issue", "list", "--parent", "6522"])
        .assert()
        .success();

    let requests = server.received_requests().await.unwrap();
    let query: std::collections::HashMap<String, String> =
        requests[0].url.query_pairs().into_owned().collect();
    assert_eq!(query["parent_id"], "6522");
    assert!(!query.contains_key("status_id"));
}

#[tokio::test]
async fn test_issue_list_search_rejects_parent() {
    let server = start_mock_server().await;

    rdm(&server)
        .args(["issue", "list", "--search", "foo", "--parent", "1"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("--search cannot be combined"));
}

#[tokio::test]
async fn test_issue_closed_on_in_get_and_list() {
    use wiremock::matchers::{method, path};
    let server = start_mock_server().await;
    let issue = |id: u32, closed_on: serde_json::Value| {
        serde_json::json!({
            "id": id,
            "subject": "Subtask",
            "project": {"id": 188, "name": "P"},
            "status": {"id": 5, "name": "Closed"},
            "priority": {"id": 2, "name": "Normal"},
            "parent": {"id": 6522},
            "closed_on": closed_on
        })
    };
    wiremock::Mock::given(method("GET"))
        .and(path("/issues/6753.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            serde_json::json!({"issue": issue(6753, "2026-11-18T07:22:07Z".into())}),
        ))
        .mount(&server)
        .await;
    wiremock::Mock::given(method("GET"))
        .and(path("/issues.json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "issues": [issue(6753, "2026-11-18T07:22:07Z".into()), issue(6754, serde_json::Value::Null)],
            "total_count": 2, "offset": 0, "limit": 25
        })))
        .mount(&server)
        .await;

    let json = json_stdout(rdm(&server).args(["--format", "json", "issue", "get", "--id", "6753"]));
    assert_eq!(json["data"]["closed_on"], "2026-11-18T07:22:07Z");

    rdm(&server)
        .args(["issue", "get", "--id", "6753"])
        .assert()
        .success()
        .stdout(predicate::str::contains(
            "| Closed | 2026-11-18T07:22:07Z |",
        ));

    let json =
        json_stdout(rdm(&server).args(["--format", "json", "issue", "list", "--parent", "6522"]));
    let issues = json["data"]["issues"].as_array().unwrap();
    assert_eq!(issues[0]["closed_on"], "2026-11-18T07:22:07Z");
    assert_eq!(issues[0]["parent"]["id"], 6522);
    assert!(issues[1]["closed_on"].is_null());
    assert!(issues[1].as_object().unwrap().contains_key("closed_on"));
}

// ============================================================================
// project get --include (issue #49)
// ============================================================================

#[tokio::test]
async fn test_project_get_include_json() {
    let server = start_mock_server().await;
    mock_project_get_with_includes().mount(&server).await;

    let json = json_stdout(rdm(&server).args([
        "--format",
        "json",
        "project",
        "get",
        "--identifier",
        "test-project",
        "--include",
        "trackers,issue_custom_fields",
    ]));
    assert_eq!(json["data"]["trackers"][1]["name"], "Feature");
    assert_eq!(json["data"]["issue_custom_fields"][0]["id"], 12);
    assert!(json["data"].get("time_entry_activities").is_none());
}

#[tokio::test]
async fn test_project_get_include_markdown_repeatable_and_deduped() {
    let server = start_mock_server().await;
    mock_project_get_with_includes().mount(&server).await;

    rdm(&server)
        .args(["project", "get", "--identifier", "test-project"])
        .args([
            "--include",
            "trackers",
            "--include",
            "issue_custom_fields,trackers",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("### Trackers"))
        .stdout(predicate::str::contains("Feature"))
        .stdout(predicate::str::contains("### Issue Custom Fields"))
        .stdout(predicate::str::contains("Department"));
}

#[tokio::test]
async fn test_project_get_without_include_sends_no_query() {
    let server = start_mock_server().await;
    mock_project_get().mount(&server).await;

    rdm(&server)
        .args(["project", "get", "--identifier", "test-project"])
        .assert()
        .success()
        .stdout(predicate::str::contains("### Trackers").not());

    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests[0].url.query(), None);
}

#[tokio::test]
async fn test_project_get_include_rejects_unknown_name() {
    let server = start_mock_server().await;

    rdm(&server)
        .args(["project", "get", "--id", "1", "--include", "bogus"])
        .assert()
        .code(2);
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn test_issue_create_reports_every_validation_error() {
    let server = start_mock_server().await;
    wiremock::Mock::given(wiremock::matchers::method("POST"))
        .and(wiremock::matchers::path("/issues.json"))
        .respond_with(
            wiremock::ResponseTemplate::new(422).set_body_json(serde_json::json!({
                "errors": ["Department cannot be blank", "Due date cannot be blank"]
            })),
        )
        .mount(&server)
        .await;

    rdm(&server)
        .args(["issue", "create", "--project", "1", "--subject", "x"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("Department cannot be blank"))
        .stderr(predicate::str::contains("Due date cannot be blank"));
}

#[tokio::test]
async fn test_time_list_group_by_fetches_all_pages() {
    // --group-by must total every matching entry, not just the first page.
    use wiremock::matchers::{method, path, query_param};
    use wiremock::Mock;

    let server = start_mock_server().await;
    let entry = |id: u32, hours: f64| {
        serde_json::json!({
            "id": id,
            "hours": hours,
            "comments": "",
            "spent_on": "2024-01-15",
            "activity": {"id": 1, "name": "Development"},
            "user": {"id": 1, "name": "Test User"},
            "project": {"id": 1, "name": "Alpha"}
        })
    };
    let page1: Vec<_> = (0..100).map(|i| entry(i, 1.0)).collect();
    Mock::given(method("GET"))
        .and(path("/time_entries.json"))
        .and(query_param("limit", "100"))
        .and(query_param("offset", "0"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "time_entries": page1, "total_count": 101, "offset": 0, "limit": 100
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/time_entries.json"))
        .and(query_param("limit", "100"))
        .and(query_param("offset", "100"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "time_entries": [entry(100, 2.5)], "total_count": 101, "offset": 100, "limit": 100
        })))
        .expect(1)
        .mount(&server)
        .await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .args(["time", "list", "--group-by", "project", "--limit", "5"]);

    let output = cmd.assert().success().get_output().stdout.clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["data"]["total_count"], 101);
    assert_eq!(json["data"]["total_hours"], 102.5);
    assert_eq!(json["meta"]["total_count"], 101);
    assert!(json["meta"].get("next_offset").is_none());
}

#[tokio::test]
async fn test_time_list_group_by_pages_without_total_count() {
    // Without total_count, keep paging until a short page instead of stopping early.
    use wiremock::matchers::{method, path, query_param};
    use wiremock::Mock;

    let server = start_mock_server().await;
    let entry = |id: u32| {
        serde_json::json!({
            "id": id,
            "hours": 1.0,
            "comments": "",
            "spent_on": "2024-01-15",
            "activity": {"id": 1, "name": "Development"},
            "user": {"id": 1, "name": "Test User"},
            "project": {"id": 1, "name": "Alpha"}
        })
    };
    let page1: Vec<_> = (0..100).map(entry).collect();
    Mock::given(method("GET"))
        .and(path("/time_entries.json"))
        .and(query_param("offset", "0"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(serde_json::json!({ "time_entries": page1 })),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/time_entries.json"))
        .and(query_param("offset", "100"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({ "time_entries": [entry(100), entry(101)] })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let mut cmd = get_binary();
    cmd.env("APPDATA", std::env::temp_dir())
        .env("LOCALAPPDATA", std::env::temp_dir())
        .args(["--url", &server.uri(), "--api-key", "test-api-key"])
        .args(["--format", "json"])
        .args(["time", "list", "--group-by", "project"]);

    let output = cmd.assert().success().get_output().stdout.clone();
    let json: serde_json::Value = serde_json::from_slice(&output).unwrap();
    assert_eq!(json["data"]["total_count"], 102);
    assert_eq!(json["data"]["total_hours"], 102.0);
}
