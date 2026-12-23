use std::path::Path;
use std::time::Duration;

use crate::duplicates::DuplicateReport;
use crate::models::{FileEntry, FileReport, ScanError, ScanResult};

/// The `n` largest files in descending size order (ties broken by path).
pub fn top_largest(files: &[FileEntry], n: usize) -> Vec<&FileEntry> {
    let mut refs: Vec<&FileEntry> = files.iter().collect();
    refs.sort_unstable_by(|a, b| {
        b.size.cmp(&a.size).then_with(|| a.path.cmp(&b.path))
    });
    refs.truncate(n);
    refs
}

/// Assemble the stable JSON/report structure.
#[allow(clippy::too_many_arguments)]
pub fn build_result(
    root: &Path,
    stats: &crate::scanner::ScanStats,
    largest: &[&FileEntry],
    duplicates: &DuplicateReport,
    duration: Duration,
) -> ScanResult {
    ScanResult {
        path: root.display().to_string(),
        total_files: stats.files.len() as u64,
        total_dirs: stats.dir_count,
        total_bytes: stats.total_bytes(),
        largest_files: largest
            .iter()
            .map(|f| FileReport {
                path: f.path.display().to_string(),
                size_bytes: f.size,
            })
            .collect(),
        duplicate_groups: duplicates.groups.clone(),
        recoverable_bytes: duplicates.recoverable_bytes,
        scan_duration_secs: duration.as_secs_f64(),
        errors: {
            let mut all = stats.errors.clone();
            all.extend(duplicates.errors.iter().cloned());
            all
        },
    }
}

/// Errors collected during scan + duplicate analysis, deduplicated by path+message.
pub fn collect_errors(stats_errors: Vec<ScanError>, dup_errors: Vec<ScanError>) -> Vec<ScanError> {
    let mut all = stats_errors;
    all.extend(dup_errors);
    all
}
