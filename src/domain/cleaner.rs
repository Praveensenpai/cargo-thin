use serde::{Deserialize, Serialize};
use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use thiserror::Error;

use crate::domain::elf::is_valid_elf_executable;
use crate::domain::project::{BinaryArtifact, ProjectInfo};
use crate::domain::scanner::refresh;

#[derive(Debug, Error)]
pub enum CleanError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("Binary verification failed after purge: {0}")]
    VerificationFailed(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CleanReport {
    pub package_name: String,
    pub bytes_before: u64,
    pub bytes_after: u64,
    pub bytes_freed: u64,
    pub binaries_preserved: usize,
}

struct StagedBinary {
    staged_path: PathBuf,
    target_rel_path: PathBuf,
    size_bytes: u64,
}

pub fn clean_project(project: &ProjectInfo, keep_both: bool) -> Result<CleanReport, CleanError> {
    clean_and_refresh(&mut project.clone(), keep_both)
}

pub(crate) fn clean_and_refresh(
    project: &mut ProjectInfo,
    keep_both: bool,
) -> Result<CleanReport, CleanError> {
    let (plan, exclusive_before) = refresh(project)?;
    let bytes_before = project.total_target_bytes;
    let to_preserve: Vec<_> = project.preserved_binaries(keep_both).collect();
    let stage_dir = project.target_path.join(".cargo_thin_stage");

    fs::create_dir(&stage_dir)?;

    let staged =
        stage_binaries(&project.target_path, &to_preserve, &stage_dir).inspect_err(|_| {
            let _ = fs::remove_dir_all(&stage_dir);
        })?;

    let result = plan.purge(keep_both);
    restore_staged_binaries(&project.target_path, &staged)?;
    fs::remove_dir_all(&stage_dir)?;
    result?;

    let (_, exclusive_after) = refresh(project)?;
    let bytes_freed = exclusive_before.saturating_sub(exclusive_after);

    Ok(CleanReport {
        package_name: project.package_name.clone(),
        bytes_before,
        bytes_after: project.total_target_bytes,
        bytes_freed,
        binaries_preserved: staged.len(),
    })
}

fn stage_binaries(
    target_dir: &Path,
    binaries: &[&BinaryArtifact],
    stage_dir: &Path,
) -> Result<Vec<StagedBinary>, CleanError> {
    let mut staged = Vec::new();

    for (idx, bin) in binaries.iter().enumerate() {
        let Ok(rel_path) = bin.path.strip_prefix(target_dir) else {
            continue;
        };

        let stage_file = stage_dir.join(format!("staged_bin_{idx}"));
        // Keep the same allocation even if the entire debug directory is removed.
        if fs::hard_link(&bin.path, &stage_file).is_err() {
            fs::copy(&bin.path, &stage_file)?;
        }

        staged.push(StagedBinary {
            staged_path: stage_file,
            target_rel_path: rel_path.to_path_buf(),
            size_bytes: bin.size_bytes,
        });
    }

    Ok(staged)
}

fn restore_staged_binaries(target_dir: &Path, staged: &[StagedBinary]) -> Result<(), CleanError> {
    for item in staged {
        let dest = target_dir.join(&item.target_rel_path);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }

        if !dest.try_exists()? && fs::hard_link(&item.staged_path, &dest).is_err() {
            fs::copy(&item.staged_path, &dest)?;
        }
        let meta = fs::metadata(&dest)?;
        let mut perms = meta.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&dest, perms)?;

        if meta.len() != item.size_bytes {
            return Err(CleanError::VerificationFailed(format!(
                "Restored binary size mismatch at {:?}: expected {}, found {}",
                dest,
                item.size_bytes,
                meta.len()
            )));
        }

        if !is_valid_elf_executable(&dest) {
            return Err(CleanError::VerificationFailed(format!(
                "Restored binary at {:?} is corrupted or invalid",
                dest
            )));
        }
    }

    Ok(())
}
