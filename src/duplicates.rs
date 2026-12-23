use std::collections::HashMap;

use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;

use crate::hasher;
use crate::models::{DuplicateGroup, FileEntry, ScanError};

/// Content-based duplicate detection over scanned files.
#[derive(Debug, Default)]
pub struct DuplicateReport {
    pub groups: Vec<DuplicateGroup>,
    pub recoverable_bytes: u64,
    pub errors: Vec<ScanError>,
}

/// Detect duplicate files by content:
///
/// 1. group indexes by size, 2. drop singleton groups, 3. BLAKE3-hash
///    candidates in parallel with buffered reads, 4. revalidate sizes so
///    files modified between scan and hash are never reported as duplicates.
pub fn find(files: &[FileEntry], progress: Option<&ProgressBar>) -> DuplicateReport {
    let mut by_size: HashMap<u64, Vec<usize>> = HashMap::new();
    // 0-byte files are excluded: they collide on size by definition but
    // contribute zero recoverable space, so reporting them is pure noise.
    for (i, f) in files.iter().enumerate().filter(|(_, f)| f.size > 0) {
        by_size.entry(f.size).or_default().push(i);
    }

    let candidate_groups: Vec<&Vec<usize>> =
        by_size.values().filter(|g| g.len() > 1).collect();
    let candidate_count: usize = candidate_groups.iter().map(|g| g.len()).sum();
    if candidate_count == 0 {
        return DuplicateReport::default();
    }

    if let Some(pb) = progress {
        pb.set_length(candidate_count as u64);
        pb.set_style(
            ProgressStyle::with_template(
                "{spinner:.cyan} {msg} {pos}/{len} files hashed",
            )
            .expect("static template is valid"),
        );
        pb.set_message("Hashing");
    }

    // Parallel hashing: one task per candidate file.
    type HashOutcome = (usize, Result<(blake3::Hash, u64), String>);
    let hashed: Vec<HashOutcome> = candidate_groups
        .par_iter()
        .flat_map_iter(|group| {
            group.iter().map(|&i| {
                let path = &files[i].path;
                let res = hasher::hash_file(path)
                    .map_err(|e| format!("hash failed: {e}"));
                if let Some(pb) = progress {
                    pb.inc(1);
                }
                (i, res)
            })
        })
        .collect();

    let mut by_hash: HashMap<blake3::Hash, Vec<usize>> = HashMap::new();
    let mut report = DuplicateReport::default();
    for (i, res) in hashed {
        match res {
            Ok((hash, size_at_open)) => {
                // Revalidate: size must match the scan-time value, and the
                // on-disk size must still match what we hashed.
                let stable = files[i].size == size_at_open
                    && std::fs::metadata(&files[i].path)
                        .map(|m| m.len() == size_at_open)
                        .unwrap_or(false);
                if stable {
                    by_hash.entry(hash).or_default().push(i);
                } else {
                    report.errors.push(ScanError {
                        path: files[i].path.display().to_string(),
                        message: "file changed during hashing; excluded from duplicate analysis"
                            .to_string(),
                    });
                }
            }
            Err(message) => report.errors.push(ScanError {
                path: files[i].path.display().to_string(),
                message,
            }),
        }
    }

    let mut groups: Vec<DuplicateGroup> = by_hash
        .into_iter()
        .filter(|(_, idxs)| idxs.len() > 1)
        .map(|(_, idxs)| {
            let size = files[idxs[0]].size;
            let mut paths: Vec<String> = idxs
                .iter()
                .map(|&i| files[i].path.display().to_string())
                .collect();
            paths.sort();
            let count = paths.len();
            DuplicateGroup {
                size_bytes: size,
                count,
                files: paths,
                recoverable_bytes: size * (count as u64 - 1),
            }
        })
        .collect();

    groups.sort_unstable_by(|a, b| {
        b.size_bytes
            .cmp(&a.size_bytes)
            .then_with(|| a.files.cmp(&b.files))
    });

    report.recoverable_bytes = groups.iter().map(|g| g.recoverable_bytes).sum();
    report.groups = groups;
    report
}
