use cargo_thin::domain::{cleaner::clean_project, project::ProjectInfo, scan_projects};
use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use tempfile::{tempdir, TempDir};

fn fixture() -> (TempDir, PathBuf) {
    let root = tempdir().unwrap();
    fs::write(root.path().join("Cargo.toml"), "[package]\nname = 'usage'").unwrap();
    let target = root.path().join("target");
    fs::create_dir_all(target.join("debug/deps")).unwrap();
    (root, target)
}

fn scan(root: &TempDir) -> ProjectInfo {
    let mut projects = scan_projects(root.path());
    assert_eq!(projects.len(), 1);
    projects.pop().unwrap()
}

fn allocated(path: &Path) -> u64 {
    fs::metadata(path).unwrap().blocks() * 512
}

#[test]
fn counts_hard_links_once_and_only_reclaims_the_last_link() {
    let (root, target) = fixture();
    let cache = target.join("debug/deps/cache");
    fs::write(&cache, vec![1; 8192]).unwrap();
    fs::hard_link(&cache, target.join("debug/deps/second")).unwrap();
    let binary = target.join("debug/tool");
    fs::copy("/bin/true", &binary).unwrap();
    fs::hard_link(&binary, target.join("debug/deps/tool-hash")).unwrap();

    let project = scan(&root);
    let freed = allocated(&cache);
    assert!(freed > 0);
    assert_eq!(project.total_target_bytes, allocated(&binary) + freed);
    assert_eq!(project.reclaimable_bytes(false), freed);
    assert_eq!(project.reclaimable_bytes(true), freed);
    let report = clean_project(&project, false).unwrap();
    assert_eq!(report.bytes_freed, freed);
    assert_eq!(report.bytes_after, allocated(&binary));
    assert!(!cache.exists());
    assert_eq!(scan(&root).reclaimable_bytes(false), 0);
}

#[test]
fn ignores_external_links_and_retained_files() {
    let (root, target) = fixture();
    let outside = root.path().join("outside");
    fs::write(&outside, vec![1; 8192]).unwrap();
    fs::hard_link(&outside, target.join("debug/deps/shared")).unwrap();
    for file in [
        "CACHEDIR.TAG",
        "debug/.cargo-lock",
        "debug/private",
        "doc/index.html",
    ] {
        let path = target.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![2; 4096]).unwrap();
    }
    let project = scan(&root);
    assert_eq!(project.reclaimable_bytes(false), 0);
    let report = clean_project(&project, false).unwrap();
    assert_eq!(report.bytes_freed, 0);
    assert!(outside.exists());
    assert!(!target.join("debug/deps").exists());
    assert_eq!(scan(&root).reclaimable_bytes(false), 0);
}

#[test]
fn measures_allocated_blocks_and_refreshes_stale_estimates() {
    let (root, target) = fixture();
    let sparse = target.join("debug/deps/sparse");
    fs::File::create(&sparse)
        .unwrap()
        .set_len(64 * 1024 * 1024)
        .unwrap();
    let project = scan(&root);
    assert_eq!(project.total_target_bytes, allocated(&sparse));
    assert_eq!(project.reclaimable_bytes(true), allocated(&sparse));
    let new_file = target.join("debug/foo.d");
    fs::write(&new_file, vec![3; 8192]).unwrap();
    let expected = allocated(&new_file) + allocated(&sparse);
    let report = clean_project(&project, true).unwrap();
    assert_eq!(report.bytes_before, expected);
    assert_eq!(report.bytes_freed, expected);
    assert_eq!(report.bytes_after, 0);
}

#[test]
fn matches_both_preservation_policies_and_repeated_cleanup() {
    for keep_both in [false, true] {
        let (root, target) = fixture();
        fs::create_dir_all(target.join("release/build")).unwrap();
        let debug = target.join("debug/tool");
        let release = target.join("release/tool");
        fs::copy("/bin/true", &debug).unwrap();
        fs::copy("/bin/true", &release).unwrap();
        let mut caches = 0;
        for file in [
            "release/build/log",
            "release/x.rmeta",
            "debug/lib.rlib",
            ".rustc_info.json",
        ] {
            let path = target.join(file);
            fs::write(&path, vec![3; 4096]).unwrap();
            caches += allocated(&path);
        }
        let project = scan(&root);
        assert_eq!(project.reclaimable_bytes(true), caches);
        assert_eq!(project.reclaimable_bytes(false), caches + allocated(&debug));
        let report = clean_project(&project, keep_both).unwrap();
        assert_eq!(report.bytes_freed, project.reclaimable_bytes(keep_both));
        assert_eq!(debug.exists(), keep_both);
        assert!(release.exists());
        assert_eq!(clean_project(&project, keep_both).unwrap().bytes_freed, 0);
    }
}

#[test]
fn preserves_shared_debug_binary_when_release_has_no_executable() {
    let (root, target) = fixture();
    fs::create_dir(target.join("release")).unwrap();
    let binary = target.join("debug/tool");
    fs::copy("/bin/true", &binary).unwrap();
    let outside = root.path().join("tool");
    fs::hard_link(&binary, &outside).unwrap();
    let cache = target.join("debug/deps/cache");
    fs::write(&cache, vec![1; 8192]).unwrap();
    let expected = allocated(&cache);
    let project = scan(&root);
    assert_eq!(project.reclaimable_bytes(false), expected);
    assert_eq!(
        clean_project(&project, false).unwrap().bytes_freed,
        expected
    );
    assert_eq!(
        fs::metadata(binary).unwrap().ino(),
        fs::metadata(outside).unwrap().ino()
    );
}
