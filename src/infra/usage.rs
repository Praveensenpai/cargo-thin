use std::collections::HashMap;
use std::fs::Metadata;
use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use walkdir::WalkDir;

use super::cleanup::CleanupPlan;
use crate::domain::project::{Reclaimable, TargetBreakdown};

#[derive(Default)]
pub(crate) struct Usage {
    pub total: u64,
    pub exclusive: u64,
    pub breakdown: TargetBreakdown,
    pub reclaimable: Reclaimable,
}

struct Allocation {
    bytes: u64,
    links: u64,
    seen: u64,
    prefer_release: bool,
    keep_both: bool,
}

impl Allocation {
    fn new(meta: &Metadata) -> Self {
        Self {
            bytes: meta.blocks() * 512,
            links: meta.nlink(),
            seen: 0,
            prefer_release: true,
            keep_both: true,
        }
    }

    fn visit(&mut self, plan: &CleanupPlan, path: &Path) {
        self.seen += 1;
        self.prefer_release &= plan.removes(path, false);
        self.keep_both &= plan.removes(path, true);
    }
}

impl Usage {
    pub fn measure(target: &Path, plan: &CleanupPlan) -> io::Result<Self> {
        let mut usage = Self::default();
        let mut shared = HashMap::new();
        for entry in WalkDir::new(target).sort_by_file_name() {
            let entry = entry?;
            if !entry.file_type().is_file() {
                continue;
            }
            let meta = entry.metadata()?;
            let path = entry.path();
            let mut single = Allocation::new(&meta);
            let allocation = if meta.nlink() == 1 {
                &mut single
            } else {
                shared
                    .entry((meta.dev(), meta.ino()))
                    .or_insert_with(|| Allocation::new(&meta))
            };
            if allocation.seen == 0 {
                usage.total += allocation.bytes;
                usage.categorize(path.strip_prefix(target).unwrap_or(path), allocation.bytes);
            }
            allocation.visit(plan, path);
            if allocation.seen == allocation.links {
                usage.count_exclusive(allocation);
            }
        }
        Ok(usage)
    }

    // A link outside target keeps the allocation alive even after a full purge.
    fn count_exclusive(&mut self, file: &Allocation) {
        self.exclusive += file.bytes;
        if file.prefer_release {
            self.reclaimable.prefer_release += file.bytes;
        }
        if file.keep_both {
            self.reclaimable.keep_both += file.bytes;
        }
    }

    fn categorize(&mut self, path: &Path, bytes: u64) {
        let bucket = match path.iter().nth(1).and_then(|s| s.to_str()) {
            Some("deps") => &mut self.breakdown.deps_bytes,
            Some("incremental") => &mut self.breakdown.incremental_bytes,
            Some("build") => &mut self.breakdown.build_bytes,
            Some(".fingerprint") => &mut self.breakdown.fingerprint_bytes,
            _ => &mut self.breakdown.other_bytes,
        };
        *bucket += bytes;
    }
}
