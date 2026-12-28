use std::{path::PathBuf, process::Command};

use assert_cmd::prelude::*;
use assert_fs::{TempDir, fixture::ChildPath, prelude::*};
use predicates::prelude::*;

mod common;

fn data_local_dir_path(home_dir: &std::path::Path) -> PathBuf {
    if cfg!(target_os = "linux") {
        return home_dir.join(".local/share/souko");
    }
    if cfg!(target_os = "macos") {
        return home_dir.join("Library/Application Support/souko");
    }
    if cfg!(target_os = "windows") {
        return home_dir.join(r"AppData\Local\souko\data");
    }
    panic!("unsupported platform");
}

fn data_local_dir(home_dir: &impl PathChild) -> ChildPath {
    home_dir.child(data_local_dir_path(std::path::Path::new("")).as_path())
}

#[test]
fn show_help_message() {
    let home = TempDir::new().unwrap();

    common::souko_cmd(home.path())
        .args(["--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage:"));
}

#[test]
fn clone_and_list() {
    let home = TempDir::new().unwrap();

    common::souko_cmd(home.path())
        .args(["clone", "gifnksm/souko"])
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    data_local_dir(&home)
        .child("root/github.com/gifnksm/souko/.git")
        .assert(predicate::path::is_dir());

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(format!(
            "{}\n",
            dunce::canonicalize(
                data_local_dir(&home)
                    .child("root/github.com/gifnksm/souko")
                    .path()
            )
            .unwrap()
            .display()
        ));
}

#[test]
fn clone_bare_creates_bare_repository_with_git_suffix() {
    let home = TempDir::new().unwrap();
    let source = home.child("source");
    Command::new("git")
        .args(["init", "--bare"])
        .arg(source.path())
        .assert()
        .success();

    let url = "https://example.com/owner/repo";
    let clone = data_local_dir(&home).child("root/example.com/owner/repo.git");
    clone.create_dir_all().unwrap();

    common::souko_cmd(home.path())
        .env("GIT_CONFIG_COUNT", "2")
        .env(
            "GIT_CONFIG_KEY_0",
            format!("url.{}.insteadOf", source.path().display()),
        )
        .env("GIT_CONFIG_VALUE_0", url)
        .env("GIT_CONFIG_KEY_1", "protocol.file.allow")
        .env("GIT_CONFIG_VALUE_1", "always")
        .args(["clone", "--bare", url])
        .assert()
        .success();

    Command::new("git")
        .current_dir(clone.path())
        .args(["rev-parse", "--is-bare-repository"])
        .assert()
        .success()
        .stdout(predicate::str::contains("true"));

    common::souko_cmd(home.path())
        .env("GIT_ALLOW_PROTOCOL", "file")
        .args(["clone", "--bare", url])
        .assert()
        .success()
        .stderr(predicate::str::contains("already cloned"));

    // The .git suffix resolves to the same bare destination.
    common::souko_cmd(home.path())
        .env("GIT_ALLOW_PROTOCOL", "file")
        .args(["clone", "--bare", "https://example.com/owner/repo.git"])
        .assert()
        .code(1)
        .stderr(predicate::str::contains("origin URL does not match"));
}

#[test]
fn clone_reports_invalid_destination_as_query_error() {
    let home = TempDir::new().unwrap();

    common::souko_cmd(home.path())
        .args(["clone", "https://example.com/owner/..git"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("invalid query"))
        .stderr(predicate::str::contains(
            "invalid repository directory name",
        ))
        .stderr(predicate::str::contains("cloning ").not());

    data_local_dir(&home)
        .child("root/example.com")
        .assert(predicate::path::missing());
}

#[test]
fn relative_integration_test_home_is_absolutized() {
    let workspace = TempDir::new().unwrap();
    let relative_home = PathBuf::from("relative-home");

    common::souko_cmd(&workspace)
        .current_dir(workspace.path())
        .env("HOME", &relative_home)
        .env("SOUKO_INTEGRATION_TEST_HOME", &relative_home)
        .args(["clone", "gifnksm/souko"])
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    let absolute_home = workspace.path().join(&relative_home);
    assert!(
        data_local_dir_path(&absolute_home)
            .join("root/github.com/gifnksm/souko/.git")
            .is_dir()
    );

    common::souko_cmd(&workspace)
        .current_dir(workspace.path())
        .env("HOME", &relative_home)
        .env("SOUKO_INTEGRATION_TEST_HOME", &relative_home)
        .args(["list"])
        .assert()
        .success()
        .stdout(format!(
            "{}\n",
            dunce::canonicalize(
                data_local_dir_path(&absolute_home)
                    .join("root/github.com/gifnksm/souko")
                    .as_path()
            )
            .unwrap()
            .display()
        ));
}
