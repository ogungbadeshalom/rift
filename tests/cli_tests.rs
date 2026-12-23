use std::process::Command;

use tempfile::TempDir;

#[allow(dead_code)]
fn rift_bin() -> &'static str {
    // Under test harness, CARGO_BIN_EXE_rift points at the debug binary.
    env!("CARGO_BIN_EXE_rift")
}

#[test]
fn cli_scan_json_is_valid() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::write(root.join("f1.txt"), b"hello world").unwrap();
    std::fs::write(root.join("f2.txt"), b"hello world").unwrap();

    let out = Command::new(rift_bin())
        .args(["scan", root.to_str().unwrap(), "--json", "--quiet"])
        .output()
        .unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    // No terminal decoration in JSON mode.
    assert!(!stdout.contains("╭"), "JSON output must be clean");
    let parsed: serde_json::Value = serde_json::from_str(&stdout)
        .expect("stdout must be valid JSON");
    assert_eq!(parsed["total_files"], 2);
    assert_eq!(parsed["duplicate_groups"][0]["count"], 2);
}

#[test]
fn cli_rejects_missing_path_with_exit_code_2() {
    let out = Command::new(rift_bin())
        .args(["scan", "Z:/no/such/dir", "--quiet"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("does not exist"));
}

#[test]
fn cli_top_flag_limit() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    for i in 0..5usize {
        std::fs::write(root.join(format!("f{i}.bin")), vec![0u8; (i + 1) * 100]).unwrap();
    }
    let out = Command::new(rift_bin())
        .args(["scan", root.to_str().unwrap(), "--top", "2", "--json", "--quiet"])
        .output()
        .unwrap();
    let parsed: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&out.stdout)).unwrap();
    assert_eq!(parsed["largest_files"].as_array().unwrap().len(), 2);
    assert_eq!(parsed["largest_files"][0]["size_bytes"], 500);
}

#[test]
fn cli_largest_subcommand() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::write(root.join("a.bin"), vec![1u8; 300]).unwrap();
    std::fs::write(root.join("b.bin"), vec![1u8; 700]).unwrap();
    let out = Command::new(rift_bin())
        .args(["largest", root.to_str().unwrap(), "--top", "1", "--json", "--quiet"])
        .output()
        .unwrap();
    let parsed: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&out.stdout)).unwrap();
    assert_eq!(parsed["largest_files"].as_array().unwrap().len(), 1);
    assert_eq!(parsed["largest_files"][0]["size_bytes"], 700);
}

#[test]
fn cli_duplicates_subcommand_json() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path();
    std::fs::write(root.join("a.txt"), b"same").unwrap();
    std::fs::write(root.join("b.txt"), b"same").unwrap();
    std::fs::write(root.join("c.txt"), b"same").unwrap();
    let out = Command::new(rift_bin())
        .args(["duplicates", root.to_str().unwrap(), "--json", "--quiet"])
        .output()
        .unwrap();
    let parsed: serde_json::Value =
        serde_json::from_str(&String::from_utf8_lossy(&out.stdout)).unwrap();
    assert_eq!(parsed["duplicate_groups"][0]["count"], 3);
    assert_eq!(parsed["recoverable_bytes"], 8);
}

#[test]
fn cli_top_flag_rejects_zero() {
    let tmp = TempDir::new().unwrap();
    let out = Command::new(rift_bin())
        .args(["scan", tmp.path().to_str().unwrap(), "--top", "0"])
        .output()
        .unwrap();
    assert!(!out.status.success(), "--top 0 must be rejected");
}
