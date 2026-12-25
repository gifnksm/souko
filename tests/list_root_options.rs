use std::{
    path::{Path, PathBuf},
    process::Command,
};

use assert_cmd::prelude::*;
use assert_fs::{TempDir, fixture::ChildPath, prelude::*};
use predicates::prelude::*;

mod common;

#[track_caller]
fn data_local_dir(home_dir: &impl PathChild) -> ChildPath {
    if cfg!(target_os = "linux") {
        return home_dir.child(".local/share/souko");
    }
    if cfg!(target_os = "macos") {
        return home_dir.child("Library/Application Support/souko");
    }
    if cfg!(target_os = "windows") {
        return home_dir.child(r"AppData\Local\souko\data");
    }
    panic!("unsupported platform");
}

#[track_caller]
fn config_dir(home_dir: &impl PathChild) -> ChildPath {
    if cfg!(target_os = "linux") {
        return home_dir.child(".config/souko");
    }
    if cfg!(target_os = "macos") {
        return home_dir.child("Library/Application Support/souko");
    }
    if cfg!(target_os = "windows") {
        return home_dir.child(r"AppData\Roaming\souko\config");
    }
    panic!("unsupported platform");
}

#[track_caller]
fn write_config(home: &TempDir, body: &str) {
    let config_dir = config_dir(home);
    config_dir.create_dir_all().unwrap();
    config_dir.child("config.toml").write_str(body).unwrap();
}

fn canonical(path: &Path) -> PathBuf {
    dunce::canonicalize(path).unwrap()
}

#[track_caller]
fn git_init(path: &Path) {
    Command::new("git").arg("init").arg(path).assert().success();
}

#[track_caller]
fn git_init_bare(path: &Path) {
    Command::new("git")
        .arg("init")
        .arg("--bare")
        .arg(path)
        .assert()
        .success();
}

#[test]
fn list_excludes_bare_repo_by_default_and_includes_it_when_enabled() {
    let home = TempDir::new().unwrap();

    common::souko_cmd(home.path())
        .args(["clone", "gifnksm/souko"])
        .assert()
        .success()
        .stdout(predicate::str::is_empty());

    let bare_repo = data_local_dir(&home).child("root/bare.git");
    bare_repo.create_dir_all().unwrap();
    git_init_bare(bare_repo.path());

    let default_repo = canonical(
        data_local_dir(&home)
            .child("root/github.com/gifnksm/souko")
            .path(),
    );
    let bare_repo = canonical(bare_repo.path());

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(default_repo.display().to_string()))
        .stdout(predicate::str::contains(bare_repo.display().to_string()).not());

    write_config(
        &home,
        r#"
[[root]]
name = "default"
include_bare_repo = true
"#,
    );

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(default_repo.display().to_string()))
        .stdout(predicate::str::contains(bare_repo.display().to_string()));
}

#[test]
fn list_excludes_hidden_dirs_by_default_and_includes_them_when_enabled() {
    let home = TempDir::new().unwrap();

    let hidden_repo = data_local_dir(&home).child("root/.hidden/repo");
    hidden_repo.create_dir_all().unwrap();
    git_init(hidden_repo.path());

    let hidden_repo = canonical(hidden_repo.path());

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(hidden_repo.display().to_string()).not());

    write_config(
        &home,
        r#"
[[root]]
name = "default"
visit_hidden_dirs = true
"#,
    );

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(hidden_repo.display().to_string()));
}

#[test]
fn list_does_not_visit_repo_subdirs_by_default_and_visits_them_when_enabled() {
    let home = TempDir::new().unwrap();

    let parent_repo = data_local_dir(&home).child("root/parent");
    parent_repo.create_dir_all().unwrap();
    git_init(parent_repo.path());

    let child_repo = parent_repo.child("child");
    child_repo.create_dir_all().unwrap();
    git_init(child_repo.path());

    let parent_repo = canonical(parent_repo.path());
    let child_repo = canonical(child_repo.path());

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(parent_repo.display().to_string()))
        .stdout(predicate::str::contains(child_repo.display().to_string()).not());

    write_config(
        &home,
        r#"
[[root]]
name = "default"
visit_repo_subdirs = true
"#,
    );

    common::souko_cmd(home.path())
        .args(["list"])
        .assert()
        .success()
        .stdout(predicate::str::contains(parent_repo.display().to_string()))
        .stdout(predicate::str::contains(child_repo.display().to_string()));
}

#[test]
fn list_resolves_root_path_relative_to_configuration_file_directory() {
    let home = TempDir::new().unwrap();

    let config_root = home.child("config-root");
    let config_dir = config_root.child("nested");
    config_dir.create_dir_all().unwrap();

    let repo = config_root.child("repos/example");
    repo.create_dir_all().unwrap();
    git_init(repo.path());

    config_dir
        .child("config.toml")
        .write_str(
            r#"
[[root]]
name = "default"
path = "../repos"
"#,
        )
        .unwrap();

    let repo = canonical(repo.path());

    common::souko_cmd(home.path())
        .args([
            "--config",
            config_dir.child("config.toml").path().to_str().unwrap(),
            "list",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains(repo.display().to_string()));
}
