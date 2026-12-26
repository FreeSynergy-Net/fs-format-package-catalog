//! The text of a small platform profile for the rows.
#![allow(dead_code)]

/// A profile file with `extra_top` after the platform and the two backend lists as written.
pub fn profile(extra_top: &str, ours: &str, third: &str) -> String {
    format!("platform = \"p\"\n{extra_top}\n[backends]\nours = {ours}\nthird-party = {third}\n")
}
