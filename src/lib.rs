//! Streaming helpers built on top of the in-crate SHA-256 implementation.

pub mod sha256;

use std::io::{self, Read};

/// Read size used when the caller does not ask for something else.
pub const DEFAULT_CHUNK: usize = 64 * 1024;

/// Upper bound accepted for a single read request.
pub const MAX_CHUNK: usize = 16 * 1024 * 1024;

/// Hash everything readable from `reader`, pulling at most `chunk` bytes per read.
///
/// The requested size is clamped to `1..=MAX_CHUNK`, so a zero or absurd value
/// still produces a correct digest.
pub fn hash_reader<R: Read>(mut reader: R, chunk: usize) -> io::Result<[u8; 32]> {
    let chunk = chunk.clamp(1, MAX_CHUNK);
    let mut hasher = sha256::Sha256::new();
    let mut buffer = vec![0u8; chunk];
    loop {
        let read = reader.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn digest_of(data: &[u8], chunk: usize) -> String {
        let hash = hash_reader(Cursor::new(data), chunk).expect("cursor read");
        sha256::to_hex(&hash)
    }

    #[test]
    fn chunk_size_does_not_change_digest() {
        let payload = vec![0x5au8; 1000];
        let expected = digest_of(&payload, 4096);
        for chunk in [1, 7, 63, 64, 65, 999] {
            assert_eq!(digest_of(&payload, chunk), expected);
        }
    }

    #[test]
    fn empty_reader_matches_empty_vector() {
        assert_eq!(digest_of(&[], 16), sha256::to_hex(&sha256::digest(b"")));
    }
}
