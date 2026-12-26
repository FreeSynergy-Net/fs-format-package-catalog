//! Pattern: Value Object – the serial of a catalog (`fs-serial`): a count that goes up with every published catalog. It is
//! only READ; whether it is newer than the last accepted one is decided by whoever holds that floor.

use std::fmt;

/// The `fs-serial` of a catalog. Ordered as the number; no arithmetic, because a serial is a name for one publication.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Serial(u64);

impl Serial {
    /// The serial with the number `number`.
    #[must_use]
    pub const fn new(number: u64) -> Self {
        Self(number)
    }

    /// The number as written in the file.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

impl fmt::Display for Serial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Serial;

    #[test]
    fn the_number_comes_back_and_the_order_is_the_number() {
        assert_eq!(Serial::new(7).get(), 7);
        assert!(Serial::new(7) < Serial::new(8));
        assert_eq!(Serial::new(u64::MAX).to_string(), "18446744073709551615");
    }
}
