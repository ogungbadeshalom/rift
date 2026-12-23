use std::path::Path;

use console::Term;

use crate::analyzer;
use crate::duplicates::DuplicateReport;
use crate::models::ScanResult;

/// Human-readable byte size with binary units.
pub fn human_bytes(bytes: u64) -> String {
    const UNITS: [&str; 7] = ["B", "KB", "MB", "GB", "TB", "PB", "EB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

const CYAN: &str = "\x1b[36m";
const DIM: &str = "\x1b[2m";
const BOLD: &str = "\x1b[1m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

fn color(code: &str, text: &str, enabled: bool) -> String {
    if enabled {
        format!("{code}{text}{RESET}")
    } else {
        text.to_string()
    }
}

/// Print the banner + scan summary + largest files, degrading without colors.
pub fn print_scan_summary(result: &ScanResult, colors: bool) {
    let term = Term::stdout();
    let width = term.size().1.clamp(20, 60) as usize;

    println!(
        "{}",
        color(CYAN, &format!("╭─{}─╮", "─".repeat(width.saturating_sub(4))), colors)
    );
    let title = format!("RIFT v{}", env!("CARGO_PKG_VERSION"));
    let subtitle = "FILE INTELLIGENCE CLI";
    println!(
        "{}",
        color(CYAN, &format!("│{:^width$}│", title, width = width - 2), colors)
    );
    println!(
        "{}",
        color(CYAN, &format!("│{:^width$}│", subtitle, width = width - 2), colors)
    );
    println!(
        "{}",
        color(CYAN, &format!("╰─{}─╯", "─".repeat(width.saturating_sub(4))), colors)
    );

    println!();
    println!("Scanning: {}", result.path);
    println!();
    println!(
        "{}",
        color(BOLD, "SCAN COMPLETE", colors)
    );
    println!();
    println!("{:<21}{}", "Files scanned:", thousands(result.total_files));
    println!("{:<21}{}", "Directories:", thousands(result.total_dirs));
    println!("{:<21}{}", "Total size:", human_bytes(result.total_bytes));
    println!(
        "{:<21}{}",
        "Duplicates found:",
        thousands(result.duplicate_groups.len() as u64)
    );
    println!(
        "{:<21}{:.2} seconds",
        "Scan duration:", result.scan_duration_secs
    );

    if !result.largest_files.is_empty() {
        println!();
        println!("{}", color(BOLD, "LARGEST FILES", colors));
        println!("{}", color(DIM, &"─".repeat(width), colors));
        for (i, f) in result.largest_files.iter().enumerate() {
            let name = std::path::Path::new(&f.path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| f.path.clone());
            println!(
                "{}. {:<28} {:>10}",
                i + 1,
                name,
                human_bytes(f.size_bytes)
            );
        }
    }

    if !result.errors.is_empty() {
        println!();
        println!(
            "{}",
            color(YELLOW, &format!("{} error(s) during scan:", result.errors.len()), colors)
        );
        for e in result.errors.iter().take(10) {
            println!("  {} {}", color(RED, "!", colors), e.message);
        }
        if result.errors.len() > 10 {
            println!("  ... and {} more", result.errors.len() - 10);
        }
    }

    println!();
    println!("{}", color(GREEN, "RESULT: Scan successful.", colors));
}

/// Print duplicate groups with paths, counts and recoverable space.
pub fn print_duplicates(result: &ScanResult, colors: bool) {
    println!();
    println!("{}", color(BOLD, "DUPLICATE GROUPS", colors));
    println!(
        "{}",
        color(DIM, &"─".repeat(Term::stdout().size().1.clamp(20, 60) as usize), colors)
    );
    if result.duplicate_groups.is_empty() {
        println!("No duplicate files found.");
    }
    for (i, g) in result.duplicate_groups.iter().enumerate() {
        println!();
        println!(
            "{}. {} x{} {}",
            i + 1,
            color(CYAN, &file_name_of(&g.files[0]), colors),
            g.count,
            color(YELLOW, &human_bytes(g.size_bytes), colors),
        );
        for p in &g.files {
            println!("    {p}");
        }
        println!(
            "    Recoverable: {}",
            human_bytes(g.recoverable_bytes)
        );
    }
    println!();
    println!(
        "Total recoverable: {}",
        human_bytes(result.recoverable_bytes)
    );
    println!();
    println!("{}", color(GREEN, "RESULT: Duplicate analysis successful.", colors));
}

fn file_name_of(path: &str) -> String {
    Path::new(path)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| path.to_string())
}

/// Emit stable machine-readable JSON (no decorations).
pub fn print_json(result: &ScanResult) -> anyhow::Result<()> {
    serde_json::to_writer_pretty(std::io::stdout().lock(), result)?;
    println!();
    Ok(())
}

/// Shared top-level run: scan + duplicates + report assembly.
pub fn run_scan(
    root: &Path,
    top: usize,
    find_duplicates: bool,
    json: bool,
    quiet: bool,
) -> anyhow::Result<ScanResult> {
    let start = std::time::Instant::now();
    let pb = if quiet || json {
        None
    } else {
        Some(indicatif::ProgressBar::new_spinner())
    };

    let stats = crate::scanner::scan(root, pb.as_ref())?;
    let dup_report = if find_duplicates {
        crate::duplicates::find(&stats.files, pb.as_ref())
    } else {
        DuplicateReport::default()
    };
    let largest = analyzer::top_largest(&stats.files, top);
    let result = analyzer::build_result(root, &stats, &largest, &dup_report, start.elapsed());
    Ok(result)
}
