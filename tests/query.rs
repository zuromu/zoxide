use std::fs;
use std::path::Path;
use std::process::Command;

use tempfile::tempdir;

fn zoxide(data_dir: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_zoxide"));
    command.env("_ZO_DATA_DIR", data_dir);
    command
}

#[test]
fn query_says_not_a_directory_for_an_existing_file() {
    let data_dir = tempdir().unwrap();
    let file_dir = tempdir().unwrap();
    let file = file_dir.path().join("some-file.txt");
    fs::write(&file, "content").unwrap();

    let output = zoxide(data_dir.path()).args(["query", file.to_str().unwrap()]).output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not a directory"), "stderr: {stderr}");
}

#[test]
fn query_says_no_match_for_a_missing_path() {
    let data_dir = tempdir().unwrap();
    let path = data_dir.path().join("does-not-exist");

    let output = zoxide(data_dir.path()).args(["query", path.to_str().unwrap()]).output().unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("no match found"), "stderr: {stderr}");
}
