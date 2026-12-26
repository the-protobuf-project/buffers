//! The 64-bit ids Cap'n Proto puts on files and types.
//!
//! An id is SHA-256 over `domain NUL name`, the first eight bytes read
//! big-endian, with the high bit set (Cap'n Proto needs ids of at least 2^63).
//! A file's id comes from its proto path; a type's id from its fully qualified
//! proto name, so moving a message between files keeps its id. This is not
//! Cap'n Proto's own derivation: the ids are written out, so the compiler never
//! derives one.

use sha2::{Digest, Sha256};

/// The high bit every Cap'n Proto id carries.
const CAPNP_ID_BIT: u64 = 1 << 63;

/// Hashes a stable name into a valid id. The domain keeps files and types
/// apart.
fn derive_capnp_id(domain: &str, name: &str) -> u64 {
    let mut h = Sha256::new();
    h.update(domain.as_bytes());
    h.update([0u8]);
    h.update(name.as_bytes());
    let sum = h.finalize();
    let mut head = [0u8; 8];
    head.copy_from_slice(&sum[..8]);
    u64::from_be_bytes(head) | CAPNP_ID_BIT
}

/// Derives a file's id from its proto path.
pub fn derive_file_id(proto_path: &str) -> u64 {
    derive_capnp_id("file", proto_path)
}

/// Derives a type's id from its fully qualified name. Messages, enums and
/// interfaces share one id space.
pub fn derive_type_id(full_name: &str) -> u64 {
    derive_capnp_id("type", full_name)
}

/// Applies a declared override; 0 means unset and `derive` runs instead.
///
/// The declared value is an int64 (a valid id reads as negative): the bits are
/// kept and the high bit is set.
pub fn resolve_capnp_id(declared: i64, derive: impl FnOnce() -> u64) -> u64 {
    if declared == 0 {
        return derive();
    }
    (declared as u64) | CAPNP_ID_BIT
}
