use std::path::PathBuf;

use serde::Serialize;

/// A regular file discovered during traversal.
#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
}

/// One largest-file entry in reports (JSON + terminal).
#[derive(Debug, Clone, Serialize)]
pub struct FileReport {
    pub path: String,
    pub size_bytes: u64,
}

/// A group of files with byte-identical content.
#[derive(Debug, Clone, Serialize)]
pub struct DuplicateGroup {
    pub size_bytes: u64,
    pub count: usize,
    pub files: Vec<String>,
    pub recoverable_bytes: u64,
}

/// A filesystem error encountered during scanning or hashing.
#[derive(Debug, Clone, Serialize)]
pub struct ScanError {
    pub path: String,
    pub message: String,
}

/// Stable JSON output structure. Bytes are the canonical measurement.
#[derive(Debug, Clone, Serialize)]
pub struct ScanResult {
    pub path: String,
    pub total_files: u64,
    pub total_dirs: u64,
    pub total_bytes: u64,
    pub largest_files: Vec<FileReport>,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub recoverable_bytes: u64,
    pub scan_duration_secs: f64,
    pub errors: Vec<ScanError>,
}
