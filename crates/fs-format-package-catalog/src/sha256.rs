//! Pattern: Value Object – a SHA-256 digest of 32 bytes. Read from 64 lower-case hex digits, or computed over bytes with
//! the `RustCrypto` `sha2` crate (foreign code, used unchanged). The crate only COMPUTES and CARRIES digests; comparing one
//! with the digest a vouch or a signature names is the caller's.

use std::fmt;

use sha2::{Digest, Sha256 as Hasher};

/// A SHA-256 digest. There is no `Default`: an all-zero digest would be a value nobody computed.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Sha256([u8; 32]);

/// The text is not 64 lower-case hex digits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotSha256Hex;

impl Sha256 {
    /// The digest of `bytes`.
    #[must_use]
    pub fn of(bytes: &[u8]) -> Self {
        let mut out = [0_u8; 32];
        out.copy_from_slice(Hasher::digest(bytes).as_slice());
        Self(out)
    }

    /// Reads exactly 64 lower-case hex digits (`0-9a-f`); upper case, other lengths and other characters are refused.
    ///
    /// # Errors
    /// [`NotSha256Hex`] for any other text.
    pub fn from_hex(text: &str) -> Result<Self, NotSha256Hex> {
        let bytes = text.as_bytes();
        if bytes.len() != 64 {
            return Err(NotSha256Hex);
        }
        let nibble = |b: u8| match b {
            b'0'..=b'9' => Ok(b - b'0'),
            b'a'..=b'f' => Ok(b - b'a' + 10),
            _ => Err(NotSha256Hex),
        };
        let mut out = [0_u8; 32];
        for (at, slot) in out.iter_mut().enumerate() {
            *slot = nibble(bytes[2 * at])? << 4 | nibble(bytes[2 * at + 1])?;
        }
        Ok(Self(out))
    }

    /// The 32 bytes.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// The 64 lower-case hex digits.
    #[must_use]
    pub fn to_hex(&self) -> String {
        const DIGITS: &[u8; 16] = b"0123456789abcdef";
        let mut text = String::with_capacity(64);
        for byte in self.0 {
            text.push(char::from(DIGITS[usize::from(byte >> 4)]));
            text.push(char::from(DIGITS[usize::from(byte & 15)]));
        }
        text
    }
}

impl fmt::Display for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl fmt::Debug for Sha256 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Sha256({})", self.to_hex())
    }
}

impl fmt::Display for NotSha256Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("not 64 lower-case hex digits")
    }
}

impl std::error::Error for NotSha256Hex {}
