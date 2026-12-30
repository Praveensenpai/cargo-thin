use std::fs;
use std::path::Path;
use toml::Value;
use walkdir::WalkDir;

use crate::domain::elf::is_valid_elf_executable;
use crate::domain::project::{BinaryArtifact, ProfileKind, ProjectInfo};
use crate::infra::{cleanup::CleanupPlan, usage::Usage};

pub fn scan_projects(root: &Path) -> Vec<ProjectInfo> {
    let mut projects = Vec::new();

    let walker = WalkDir::new(root)
        .max_depth(4)
        .into_iter()
        .filter_entry(|e| {
            let name = e.file_name().to_string_lossy();
            name != "target" && name != ".git" && name != "node_modules"
        });

    for entry in walker.filter_map(Result::ok) {
        if entry.file_name() != "Cargo.toml" {
            continue;
        }
        let project_dir = entry.path().parent().unwrap_or(root);
        let target_dir = project_dir.join("target");
        if !target_dir.is_dir() {
            continue;
        }
        match inspect_project(project_dir, &target_dir) {
            Ok(info) => projects.push(info),
            Err(e) => eprintln!("Cannot measure {}: {e}", target_dir.display()),
        }
    }

    projects.sort_by_key(|a| std::cmp::Reverse(a.total_target_bytes));
    projects
}

fn inspect_project(project_dir: &Path, target_dir: &Path) -> std::io::Result<ProjectInfo> {
    let cargo_toml_path = project_dir.join("Cargo.toml");
    let package_name = parse_package_name(&cargo_toml_path).unwrap_or_else(|| {
        project_dir
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string())
    });

    let mut project = ProjectInfo {
        root_path: project_dir.to_path_buf(),
        package_name,
        target_path: target_dir.to_path_buf(),
        selected: true,
        ..ProjectInfo::default()
    };
    refresh(&mut project)?;
    Ok(project)
}

pub(crate) fn refresh(project: &mut ProjectInfo) -> std::io::Result<(CleanupPlan, u64)> {
    let target = &project.target_path;
    project.binaries = discover_binaries(target);
    let plan = CleanupPlan::new(project)?;
    let usage = Usage::measure(target, &plan)?;
    project.total_target_bytes = usage.total;
    project.breakdown = usage.breakdown;
    project.reclaimable = usage.reclaimable;
    Ok((plan, usage.exclusive))
}

fn parse_package_name(cargo_toml_path: &Path) -> Option<String> {
    let content = fs::read_to_string(cargo_toml_path).ok()?;
    let parsed: Value = toml::from_str(&content).ok()?;
    let name = parsed.get("package")?.get("name")?.as_str()?;
    Some(name.to_string())
}

fn discover_binaries(target_dir: &Path) -> Vec<BinaryArtifact> {
    let mut binaries = Vec::new();
    let profiles = [
        (ProfileKind::Release, target_dir.join("release")),
        (ProfileKind::Debug, target_dir.join("debug")),
    ];

    for (kind, profile_dir) in profiles {
        if !profile_dir.is_dir() || profile_dir.is_symlink() {
            continue;
        }

        let Ok(entries) = fs::read_dir(&profile_dir) else {
            continue;
        };

        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_symlink() && is_valid_elf_executable(&path) {
                let filename = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);

                binaries.push(BinaryArtifact {
                    path,
                    filename,
                    profile: kind,
                    size_bytes,
                    is_valid_elf: true,
                });
            }
        }
    }

    binaries
}
