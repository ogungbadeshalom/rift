use std::path::Path;
use std::time::Instant;

use anyhow::{bail, Context, Result};
use indicatif::{ProgressBar, ProgressStyle};
use walkdir::WalkDir;

use crate::models::{FileEntry, ScanError};

/// Result of a metadata-only recursive scan.
#[derive(Debug, Default)]
pub struct ScanStats {
    pub files: Vec<FileEntry>,
    pub dir_count: u64,
    pub errors: Vec<ScanError>,
}

impl ScanStats {
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

fn spinner(pb: &ProgressBar, message: &str) {
    pb.set_style(
        ProgressStyle::with_template("{spinner:.cyan} {msg} {pos} entries")
            .expect("static template is valid"),
    );
    pb.set_message(message.to_string());
}

/// Recursively scan `root` for regular files and directories.
///
/// - Does not follow symbolic links (symlink entries themselves are skipped).
/// - Traversal, metadata and read errors are collected, not fatal.
/// - The root directory itself is counted in `dir_count`.
pub fn scan(root: &Path, progress: Option<&ProgressBar>) -> Result<ScanStats> {
    let meta = std::fs::metadata(root)
        .with_context(|| format!("cannot access '{}'", root.display()))?;
    if !meta.is_dir() {
        bail!("'{}' is not a directory", root.display());
    }

    let start = Instant::now();
    if let Some(pb) = progress {
        spinner(pb, "Scanning");
    }

    let mut stats = ScanStats::default();
    for entry in WalkDir::new(root).follow_links(false) {
        let entry = match entry {
            Ok(e) => e,
            Err(err) => {
                let path = err
                    .path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| root.display().to_string());
                stats.errors.push(ScanError {
                    path,
                    message: err.to_string(),
                });
                continue;
            }
        };

        let ft = entry.file_type();
        if ft.is_symlink() {
            // Never follow links; do not count them as files or directories.
            continue;
        }
        if ft.is_dir() {
            stats.dir_count += 1;
        } else if ft.is_file() {
            match entry.metadata() {
                Ok(md) => stats.files.push(FileEntry {
                    path: entry.into_path(),
                    size: md.len(),
                }),
                Err(err) => stats.errors.push(ScanError {
                    path: entry.path().display().to_string(),
                    message: format!("metadata failed: {err}"),
                }),
            }
        }
        if let Some(pb) = progress {
            pb.inc(1);
        }
    }

    if let Some(pb) = progress {
        pb.finish_with_message(format!("Scanned in {:.2?}", start.elapsed()));
    }
    Ok(stats)
}
