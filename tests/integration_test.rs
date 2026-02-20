use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("Memory bridge"));
}

#[test]
fn test_cli_version() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("0.1.0"));
}

#[test]
fn test_cli_subcommands() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("status"))
        .stdout(predicate::str::contains("add"))
        .stdout(predicate::str::contains("search"))
        .stdout(predicate::str::contains("sync"))
        .stdout(predicate::str::contains("tags"));
}

#[test]
fn test_add_command_requires_text() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("add")
        .assert()
        .failure();
}

#[test]
fn test_search_command() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("search")
        .arg("test query")
        .arg("--limit")
        .arg("5")
        .assert()
        .failure(); // Should fail because Ollama/Qdrant not running
}

#[test]
fn test_status_command() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("status")
        .assert()
        .failure(); // Should fail because services not running
}

#[test]
fn test_tags_list_command() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("tags")
        .arg("list")
        .assert()
        .failure(); // Should fail because Qdrant not running
}

#[test]
fn test_verbose_flag() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("--verbose")
        .arg("status")
        .assert()
        .failure();
}

#[test]
fn test_json_flag() {
    let mut cmd = Command::cargo_bin("mem0-bridge").unwrap();
    cmd.arg("--json")
        .arg("status")
        .assert()
        .failure();
}
