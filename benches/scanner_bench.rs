use std::fs;
use std::io::Write;
use std::time::Instant;

use rift_lib::duplicates;
use rift_lib::scanner;

/// Bench: scan + duplicate detection on generated datasets.
/// Runs as `cargo bench` (harness = false); prints timings to stdout.
fn make_tree(root: &std::path::Path, files: usize, dup_ratio: f64) {
    fs::create_dir_all(root).unwrap();
    let mut content_cache: Vec<Vec<u8>> = Vec::new();
    for i in 0..files {
        let size = 128 + (i % 7) * 1024; // 128 B .. ~7 KiB
        let data = if (i as f64) < files as f64 * dup_ratio {
            // duplicate distribution: reuse every 4th unique content
            let cache_idx = i % 4;
            if cache_idx >= content_cache.len() {
                content_cache.push(vec![(i % 251) as u8; size]);
            }
            content_cache[cache_idx].clone()
        } else {
            vec![(i % 251) as u8; size]
        };
        let dir = root.join(format!("d{}", i % 10));
        fs::create_dir_all(&dir).unwrap();
        let mut f = fs::File::create(dir.join(format!("f{i}.bin"))).unwrap();
        f.write_all(&data).unwrap();
    }
}

fn run(name: &str, files: usize) {
    let tmp = tempfile::TempDir::new().unwrap();
    let root = tmp.path();
    let t0 = Instant::now();
    make_tree(root, files, 0.25);
    let gen = t0.elapsed();

    let t1 = Instant::now();
    let stats = scanner::scan(root, None).unwrap();
    let scan_t = t1.elapsed();

    let t2 = Instant::now();
    let dups = duplicates::find(&stats.files, None);
    let dup_t = t2.elapsed();

    let total = stats.total_bytes();
    println!(
        "{name}: {files} files, {:.1} KiB total | gen {gen:.2?} | scan-only {scan_t:.2?} ({:.0} files/s) | dup-detect {dup_t:.2?} | groups {} | recoverable {} B",
        total as f64 / 1024.0,
        files as f64 / scan_t.as_secs_f64(),
        dups.groups.len(),
        dups.recoverable_bytes,
    );
}

fn main() {
    run("bench-100", 100);
    run("bench-1k", 1_000);
    run("bench-10k", 10_000);
}
