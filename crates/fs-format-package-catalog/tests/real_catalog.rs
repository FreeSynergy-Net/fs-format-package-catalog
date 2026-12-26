//! Rows on a copy of the real signed catalog and of the example of the catalog format (read-only copies, see data/README.md).

use fs_core_time::Utc;
use fs_format_package_catalog::{CatalogLimits, OfferKind, Requires, Schema, Serial, parse};

mod common;

const REAL: &[u8] = include_bytes!("data/catalog.xml");
const EXAMPLE: &[u8] = include_bytes!("data/catalog.example.xml");

#[test]
fn the_real_catalog_reads_whole() {
    let catalog = parse(REAL, &CatalogLimits::default()).expect("the real catalog reads");
    assert_eq!(catalog.head.serial, Serial::new(1_798_065_004));
    assert_eq!(
        catalog.head.expires,
        Some(Utc::from_millis(1_801_089_004_000))
    );
    assert_eq!(catalog.head.schema, Schema::One);
    assert_eq!(catalog.head.origin.as_deref(), Some("freesynergy"));
    assert_eq!(catalog.offers.len(), 52);
    assert_eq!(
        catalog.left_out,
        [],
        "nothing of the real catalog is left out"
    );
    let first = &catalog.offers[0];
    assert_eq!(first.id.as_str(), "fs-installer");
    assert_eq!(first.kind, OfferKind::Program);
    assert_eq!(first.title.exact(None), Some("Installer"));
    assert!(
        first
            .summary
            .exact(Some("de"))
            .is_some_and(|s| s.starts_with("Arbeitsversion"))
    );
    assert!(
        first
            .description
            .exact(Some("en"))
            .is_some_and(|d| !d.contains("<p>"))
    );
    let artifacts: usize = catalog
        .offers
        .iter()
        .flat_map(|o| &o.releases)
        .map(|r| r.artifacts.len())
        .sum();
    assert_eq!(artifacts, 76);
    let kinds = |k: &OfferKind| catalog.offers.iter().filter(|o| &o.kind == k).count();
    assert_eq!(
        (
            kinds(&OfferKind::Program),
            kinds(&OfferKind::Component),
            kinds(&OfferKind::Server)
        ),
        (14, 37, 1)
    );
}

#[test]
fn the_real_catalog_carries_requirements_and_declared_parts() {
    let catalog = parse(REAL, &CatalogLimits::default()).expect("reads");
    let people = catalog
        .offers
        .iter()
        .find(|o| o.id.as_str() == "fs-people")
        .expect("fs-people is offered");
    let Requires::Listed(needed) = &people.requires else {
        panic!("the requirements of fs-people are carried");
    };
    let ids: Vec<&str> = needed.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        ["fs-module-person", "fs-frontend-people-people-manager"]
    );
    let declaring: Vec<_> = catalog
        .offers
        .iter()
        .filter(|o| !o.declared.is_empty())
        .collect();
    assert_ne!(declaring.len(), 0);
    let entry = declaring
        .iter()
        .flat_map(|o| &o.declared.kinds)
        .find(|k| k.kind == "CatalogEntry")
        .expect("the declared kind CatalogEntry");
    assert_eq!(entry.fields[2].name, "description");
    assert_eq!(entry.fields[2].basic, "multilineText");
    let artifact = &catalog.offers[0].releases[0].artifacts[0];
    assert_eq!(artifact.sha256.to_hex().len(), 64);
    assert_eq!(artifact.format, "rpm");
    assert_eq!(
        artifact.signature.as_deref(),
        Some(
            "https://github.com/FreeSynergy-Net/fs-installer/releases/download/v0.0.6/fs-installer-0.0.6-1.noarch.rpm.asc"
        )
    );
}

#[test]
fn the_example_of_format_two_reads() {
    // The unchanged example has no `fs-issued`: schema 2 refuses it (the repository of the example needs the attribute).
    assert_eq!(
        parse(EXAMPLE, &CatalogLimits::default()).map(|_| ()),
        Err(fs_format_package_catalog::ParseError::MissingIssued)
    );
    let fixed = common::example_with_freshness();
    let catalog = parse(&fixed, &CatalogLimits::default()).expect("the example reads");
    assert_eq!(catalog.head.schema, Schema::Two);
    assert_eq!(
        (catalog.head.serial, catalog.head.expires),
        (Serial::new(0), Some(Utc::from_millis(1000)))
    );
    let notes = &catalog.offers[0];
    assert_eq!(notes.media_types, ["text/markdown", "text/calendar"]);
    assert_eq!(notes.custom_value("fs:maker"), Some("Example Makers"));
    assert!(
        notes
            .icon
            .as_ref()
            .is_some_and(|i| i.sha256.to_hex().len() == 64)
    );
    assert_eq!(notes.releases.len(), 2);
    assert_eq!(
        notes.releases[0].artifacts[0].installed_size,
        Some(4_194_304)
    );
    assert_eq!(notes.releases[1].artifacts, []);
    let server = &catalog.offers[1];
    assert_eq!(server.kind, OfferKind::Server);
    let deb = &server.releases[0].artifacts[1];
    assert_eq!(deb.format, "deb");
    assert!(
        deb.signature
            .as_deref()
            .is_some_and(|s| s.ends_with(".deb.asc"))
    );
    let main = server.releases[0].artifacts[0].signature.as_deref();
    assert!(
        main.is_some_and(|s| s.ends_with(".tar.gz.asc")),
        "the main artifact takes fs:signature, the deb its own"
    );
}
