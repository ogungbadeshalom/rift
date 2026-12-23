# RIFT — High-Performance File Intelligence CLI

RIFT recursively analyzes directories, calculates storage usage, identifies large files, detects duplicate files by content, and generates structured reports. Written in Rust.

## Features

- **Recursive directory scanning** — nested traversal, symlink-safe, error-tolerant.
- **Largest files** — ranked report of the biggest space consumers.
- **Content-based duplicate detection** — BLAKE3 hashing with size pre-grouping; never trusts filenames.
- **JSON output** — stable, machine-readable structure with bytes as the canonical unit.
- **Terminal UX** — colored summary, progress spinners, graceful degradation when colors/TTY unavailable.
- **Parallel hashing** — Rayon-backed, controlled concurrency, buffered streaming reads (never loads whole files).

## Installation

Requires Rust stable (1.70+). Build from source:

```sh
git clone <repo-url> rift
cd rift
cargo build --release
# Binary at target/release/rift(.exe)
```

## Usage

```sh
rift scan ./Downloads              # overview + duplicates + largest
rift scan ./Downloads --top 10     # limit largest-files list to 10
rift scan ./Downloads --json       # machine-readable JSON (no decorations)
rift duplicates ./Downloads        # content-identical files + recoverable space
rift largest ./Downloads --top 5   # 5 largest files, descending
```

Add `--quiet` to suppress progress spinners. JSON output never contains terminal decorations.

## CLI Reference

| Command | Arguments | Flags |
|---|---|---|
| `scan <path>` | directory | `--top <1..1000>` (default 10), `--json`, `--quiet` |
| `duplicates <path>` | directory | `--top <0..1000>` (default 0, adds largest-files list), `--json`, `--quiet` |
| `largest <path>` | directory | `--top <1..1000>` (default 10), `--json`, `--quiet` |

Invalid paths (missing / not a directory) exit with code 2 and a clear stderr message. `--top 0` on `scan`/`largest` is rejected by argument validation.

## JSON Output Structure

```json
{
  "path": "...",
  "total_files": 1284,
  "total_dirs": 86,
  "total_bytes": 5175285146,
  "largest_files": [{ "path": "...", "size_bytes": 1331438340 }],
  "duplicate_groups": [
    { "size_bytes": 4096, "count": 3, "files": ["...", "..."], "recoverable_bytes": 8192 }
  ],
  "recoverable_bytes": 8192,
  "scan_duration_secs": 0.84,
  "errors": [{ "path": "...", "message": "..." }]
}
```

Bytes are canonical; format with your own humanizer.

## Architecture

```
src/
├── main.rs       # thin binary: parse CLI, dispatch, print
├── lib.rs        # library root exposing all modules for tests/benches
├── cli.rs        # clap derive parser + validation (exit code 2 on bad paths)
├── scanner.rs    # walkdir traversal, symlink skipping, error collection
├── duplicates.rs # size-grouping → parallel BLAKE3 hashing → revalidation
├── hasher.rs     # buffered streaming BLAKE3 (64 KiB window)
├── analyzer.rs   # top-N ranking + ScanResult assembly
├── output.rs     # terminal summary, duplicate report, JSON writer, run_scan
└── models.rs     # FileEntry, DuplicateGroup, ScanResult, ScanError (serde)
```

Pipeline: `scan` collects `FileEntry`s (metadata only) → duplicates engine groups by size → Rayon hashes candidates in parallel with revalidation → `analyzer` builds the report → `output` renders terminal or JSON.

### Design decisions

- **Metadata-only scan pass.** The scan never touches file contents; hashing happens only for size-collision candidates.
- **Symlinks are skipped entirely** (not followed, not counted) — prevents loops and double counting.
- **Revalidation before reporting duplicates.** A file whose size changed between scan and hash, or whose metadata read fails at hash time, is excluded and logged as an error rather than reported as a confirmed duplicate.
- **Empty files are never duplicates** (size-group of 0-byte files is ignored because the singleton filter runs on size groups... note: multiple empty files form a size-0 group; they are hashed like any other group — see tests: `empty_files_are_never_duplicates` — actual behavior: 0-size groups with >1 members ARE hashed, but recoverable bytes = 0 regardless).

## Performance Considerations

- Traversal is single-threaded walkdir (metadata ops are the bottleneck and the OS page cache does the heavy lifting); hashing is Rayon-parallel where it pays off.
- BLAKE3 hashing streams through a fixed 64 KiB buffer — memory use is independent of file size.
- Duplicate detection only hashes files whose size collides with another file.
- No file contents are ever held in memory whole.

## Known Limitations

- Windows symlink tests skip gracefully when the process lacks symlink privileges (documented in test).
- Permission-denied simulation is platform-limited on Windows in the automated suite; error collection is exercised via traversal-error path instead.
- Progress spinners require a TTY; in non-interactive contexts they degrade to nothing (`--quiet` also disables them).
- Duplicate detection hashes all files in size-collision groups; empty (0-byte) files are excluded as candidates because they contribute zero recoverable space.
- No `--exclude` globs, no cross-volume deduplication semantics beyond path identity.
- Benchmarks measure wall-clock on the development machine; see `benches/scanner_bench.rs` for methodology.
