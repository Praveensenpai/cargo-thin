use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::domain::project::ProjectInfo;

/// The same paths drive both the preview and the purge.
#[derive(Default)]
pub(crate) struct CleanupPlan {
    directories: Vec<PathBuf>,
    files: HashSet<PathBuf>,
    drop_debug: Option<PathBuf>,
    binaries: HashSet<PathBuf>,
    preserved: HashSet<PathBuf>,
}

impl CleanupPlan {
    pub fn new(project: &ProjectInfo) -> io::Result<Self> {
        let target = &project.target_path;
        let mut plan = Self {
            binaries: project.binaries.iter().map(|b| b.path.clone()).collect(),
            preserved: project
                .preserved_binaries(false)
                .map(|b| b.path.clone())
                .collect(),
            ..Self::default()
        };
        let debug = target.join("debug");
        let release = target.join("release");
        if debug.is_dir() && release.is_dir() {
            plan.drop_debug = Some(debug.clone());
        }
        for dir in [debug, release] {
            if dir.is_dir() && !dir.is_symlink() {
                plan.add_profile(&dir)?;
            }
        }
        let tmp = target.join("tmp");
        if tmp.is_dir() {
            plan.directories.push(tmp);
        }
        let info = target.join(".rustc_info.json");
        if info.is_file() {
            plan.files.insert(info);
        }
        Ok(plan)
    }

    fn add_profile(&mut self, dir: &Path) -> io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if kind.is_dir()
                && matches!(
                    &*name,
                    "deps" | "incremental" | "build" | ".fingerprint" | "examples"
                )
            {
                self.directories.push(entry.path());
            }
            if kind.is_file() && [".d", ".rlib", ".rmeta"].iter().any(|s| name.ends_with(s)) {
                self.files.insert(entry.path());
            }
        }
        Ok(())
    }

    pub fn removes(&self, path: &Path, keep_both: bool) -> bool {
        let drop_debug = !keep_both
            && self
                .drop_debug
                .as_ref()
                .is_some_and(|d| path.starts_with(d));
        if self.binaries.contains(path) {
            return drop_debug && !self.preserved.contains(path);
        }
        drop_debug
            || self.files.contains(path)
            || self.directories.iter().any(|d| path.starts_with(d))
    }

    pub fn purge(&self, keep_both: bool) -> io::Result<()> {
        let drop_debug = self.drop_debug.as_ref().filter(|_| !keep_both);
        for file in &self.files {
            if drop_debug.is_none_or(|d| !file.starts_with(d)) {
                fs::remove_file(file)?;
            }
        }
        for dir in &self.directories {
            if drop_debug.is_none_or(|d| !dir.starts_with(d)) {
                fs::remove_dir_all(dir)?;
            }
        }
        if let Some(dir) = drop_debug {
            fs::remove_dir_all(dir)?;
        }
        Ok(())
    }
}
