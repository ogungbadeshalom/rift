use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use blake3::Hash;

/// Size of the buffered read window. Files are streamed, never loaded whole.
const BUFFER_SIZE: usize = 64 * 1024;

/// Hash a file's content with BLAKE3 using buffered streaming reads.
///
/// Returns the hash and the file size observed at open time, so callers can
/// detect files that changed between metadata collection and hashing.
pub fn hash_file(path: &Path) -> std::io::Result<(Hash, u64)> {
    let file = File::open(path)?;
    let meta = file.metadata()?;
    let mut reader = BufReader::with_capacity(BUFFER_SIZE, file);
    let mut hasher = blake3::Hasher::new();
    let mut buf = vec![0u8; BUFFER_SIZE];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok((hasher.finalize(), meta.len()))
}
