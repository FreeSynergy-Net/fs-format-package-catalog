//! Each bound refuses one over, and each row has its mutant twin: the same file passes with that one bound raised.

mod common;

use common::{artifact, component, good, read, read_with};
use fs_format_package_catalog::{CatalogLimits, Field, ParseError, Place};

fn place(field: Field) -> Place {
    Place {
        component: Some(0),
        id: Some("a".to_owned()),
        field,
    }
}

#[test]
fn too_many_components() {
    let xml = good(
        &(0..3)
            .map(|i| component(&format!("c{i}"), ""))
            .collect::<String>(),
    );
    let limits = CatalogLimits::default().with_max_components(2);
    assert_eq!(
        read_with(&xml, &limits),
        Err(ParseError::TooManyComponents { count: 3, limit: 2 })
    );
    assert!(
        read_with(&xml, &limits.with_max_components(3)).is_ok(),
        "mutant"
    );
}

#[test]
fn a_text_over_the_bound() {
    let xml = good(&component(
        "a",
        &format!("<description><p>{}</p></description>", "x".repeat(100)),
    ));
    let limits = CatalogLimits::default().with_max_text_bytes(100);
    let refused = ParseError::TextTooLong {
        place: place(Field::Description),
        limit: 100,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    assert!(
        read_with(&xml, &limits.with_max_text_bytes(107)).is_ok(),
        "mutant: the markup counts"
    );
}

#[test]
fn a_custom_value_over_the_text_bound() {
    let xml = good(&component(
        "a",
        &format!(
            "<custom><value key=\"fs:maker\">{}</value></custom>",
            "m".repeat(50)
        ),
    ));
    let limits = CatalogLimits::default().with_max_text_bytes(49);
    let refused = ParseError::TextTooLong {
        place: place(Field::Custom),
        limit: 49,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    assert!(
        read_with(&xml, &limits.with_max_text_bytes(50)).is_ok(),
        "mutant"
    );
}

#[test]
fn too_many_releases() {
    let releases = (0..3)
        .map(|i| format!("<release version=\"0.0.{i}\"/>"))
        .collect::<Vec<_>>()
        .concat();
    let xml = good(&component("a", &format!("<releases>{releases}</releases>")));
    let limits = CatalogLimits::default().with_max_releases(2);
    let refused = ParseError::TooMany {
        place: place(Field::Release),
        count: 3,
        limit: 2,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    assert!(
        read_with(&xml, &limits.with_max_releases(3)).is_ok(),
        "mutant"
    );
}

#[test]
fn too_many_artifacts() {
    let three = artifact().repeat(3);
    let xml = good(&component(
        "a",
        &format!(
            "<releases><release version=\"1\"><artifacts>{three}</artifacts></release></releases>"
        ),
    ));
    let limits = CatalogLimits::default().with_max_artifacts(2);
    let refused = ParseError::TooMany {
        place: place(Field::Artifact),
        count: 3,
        limit: 2,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    let read = read_with(&xml, &limits.with_max_artifacts(3)).expect("mutant");
    assert_eq!(read.offers[0].releases[0].artifacts.len(), 3);
}

#[test]
fn too_many_custom_values() {
    let values = (0..3)
        .map(|i| format!("<value key=\"k{i}\">v</value>"))
        .collect::<Vec<_>>()
        .concat();
    let xml = good(&component("a", &format!("<custom>{values}</custom>")));
    let limits = CatalogLimits::default().with_max_custom_values(2);
    let refused = ParseError::TooMany {
        place: place(Field::Custom),
        count: 3,
        limit: 2,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    assert!(
        read_with(&xml, &limits.with_max_custom_values(3)).is_ok(),
        "mutant"
    );
}

#[test]
fn too_many_media_types() {
    let types = (0..3)
        .map(|i| format!("<mediatype>text/x-{i}</mediatype>"))
        .collect::<Vec<_>>()
        .concat();
    let xml = good(&component("a", &format!("<provides>{types}</provides>")));
    let limits = CatalogLimits::default().with_max_custom_values(2);
    let refused = ParseError::TooMany {
        place: place(Field::MediaType),
        count: 3,
        limit: 2,
    };
    assert_eq!(read_with(&xml, &limits), Err(refused));
    assert!(
        read_with(&xml, &limits.with_max_custom_values(3)).is_ok(),
        "mutant"
    );
}

#[test]
fn the_defaults_are_the_documented_numbers() {
    let limits = CatalogLimits::default();
    assert_eq!(limits.max_bytes(), 8 * 1024 * 1024);
    assert_eq!(
        (
            limits.max_components(),
            limits.max_releases(),
            limits.max_artifacts(),
            limits.max_custom_values()
        ),
        (4096, 256, 64, 256)
    );
    assert_eq!(limits.max_text_bytes(), 16 * 1024);
    assert!(read(&good("")).is_ok(), "an empty catalog is a catalog");
}
