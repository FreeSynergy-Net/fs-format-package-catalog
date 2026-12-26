//! Every number attribute of the root (`fs-serial`, `fs-expires`, `fs-issued`) is ASCII digits only: no sign, no white space,
//! not empty. Each refusal has the twin `1`; leading zeros are accepted (as before this row: `007` reads as 7).

mod common;

use common::{catalog, read};
use fs_format_package_catalog::ParseError;

/// The root attributes with `attribute` set to `written` and the others valid (schema 1 needs only the serial).
fn root_with(
    attribute: &str,
    written: &str,
) -> Result<fs_format_package_catalog::CatalogHead, ParseError> {
    let mut attributes = vec![("fs-serial", "1"), ("fs-expires", "1"), ("fs-issued", "1")];
    for pair in &mut attributes {
        if pair.0 == attribute {
            pair.1 = written;
        }
    }
    let text: Vec<String> = attributes
        .iter()
        .map(|(name, value)| format!("{name}=\"{value}\""))
        .collect();
    read(&catalog(&text.join(" "), "")).map(|c| c.head)
}

#[test]
fn a_number_attribute_is_digits_only_with_a_twin() {
    for attribute in ["fs-serial", "fs-expires", "fs-issued"] {
        assert!(root_with(attribute, "1").is_ok(), "{attribute}: twin 1");
        for bad in ["+1", "-1", " 1", "1 ", ""] {
            assert!(
                matches!(
                    root_with(attribute, bad),
                    Err(ParseError::NotANumber { attribute: named }) if named == attribute
                ),
                "{attribute}: {bad:?} must be refused as not a number"
            );
        }
    }
}

#[test]
fn leading_zeros_are_still_accepted() {
    for attribute in ["fs-serial", "fs-expires", "fs-issued"] {
        assert!(root_with(attribute, "007").is_ok(), "{attribute}: 007");
    }
    assert_eq!(
        root_with("fs-serial", "007").expect("reads").serial.get(),
        7
    );
}
