use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use tempfile::TempDir;

fn create_project(root: &Path, name: &str) -> PathBuf {
    let proj = root.join(name);
    let deps = proj.join("target").join("debug").join("deps");
    fs::create_dir_all(&deps).expect("create deps dir");
    fs::write(
        proj.join("Cargo.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    )
    .expect("write Cargo.toml");
    let cache = deps.join("cache.bin");
    fs::write(&cache, vec![b'x'; 4096]).expect("write cache file");
    cache
}

fn run_bin(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-thin"))
        .env("CARGO_THIN_NO_UPDATE_CHECK", "1")
        .args(args)
        .output()
        .expect("run cargo-thin")
}

#[test]
fn rejects_yes_alone_for_single_project_with_exit_2() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = create_project(tmp.path(), "solo");
    let path = tmp.path().to_str().expect("utf8 path");
    let out = run_bin(&["--path", path, "--yes"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("--all --yes"));
    assert!(cache.exists(), "cache must not be deleted on --yes alone");
}

#[test]
fn rejects_yes_alone_for_multiple_projects_and_plain_mode() {
    let tmp = TempDir::new().expect("temp dir");
    let c1 = create_project(tmp.path(), "alpha");
    let c2 = create_project(tmp.path(), "beta");
    let path = tmp.path().to_str().expect("utf8 path");
    let out = run_bin(&["--path", path, "--plain", "--yes"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(c1.exists() && c2.exists());
}

#[test]
fn all_and_yes_cleans_discovered_projects() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = create_project(tmp.path(), "solo");
    let path = tmp.path().to_str().expect("utf8 path");
    let out = run_bin(&["--path", path, "--all", "--yes"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(!cache.exists(), "expected cache cleanup with --all --yes");
}

#[test]
fn dry_run_json_and_plain_remain_read_only() {
    let tmp = TempDir::new().expect("temp dir");
    let cache = create_project(tmp.path(), "solo");
    let path = tmp.path().to_str().expect("utf8 path");

    for args in [
        vec!["--path", path, "--dry-run"],
        vec!["--path", path, "--yes", "--dry-run"],
        vec!["--path", path, "--json"],
        vec!["--path", path, "--yes", "--json"],
    ] {
        let out = run_bin(&args);
        assert_eq!(out.status.code(), Some(0), "args={args:?}");
        assert!(cache.exists(), "read-only mode deleted cache: {args:?}");
    }

    let plain = run_bin(&["--path", path, "--plain"]);
    assert_eq!(plain.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&plain.stdout).contains("--all --yes"));
    assert!(cache.exists());
}

#[test]
fn rejects_removed_thin_subcommand() {
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().to_str().expect("utf8 path");
    let out = run_bin(&["thin", "--path", path, "--dry-run"]);
    assert_eq!(out.status.code(), Some(2));
}
