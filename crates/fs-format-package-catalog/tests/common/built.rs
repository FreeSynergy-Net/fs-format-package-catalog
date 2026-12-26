//! Parts for the rows on the builders: small valid values, each one built through the public builders only.
#![allow(dead_code)]

use fs_core_time::Utc;
use fs_format_package_catalog::{
    Backend, BackendEntry, Backends, Catalog, CatalogHead, CatalogLimits, ContractVersion, Icon,
    OfferArtifact, OfferKind, OfferRelease, OfferScreenshot, PackageId, Requirement, Schema,
    Serial, Sha256, SoftwareOffer, Texts,
};

pub fn id(text: &str) -> PackageId {
    PackageId::parse(text).expect("an id")
}

pub fn texts(text: &str) -> Texts {
    Texts::new(vec![(None, text.to_owned())]).expect("texts")
}

pub fn sha(byte: u8) -> Sha256 {
    Sha256::of(&[byte])
}

pub fn offer(name: &str) -> SoftwareOffer {
    SoftwareOffer::new(id(name), texts("Title"), texts("Summary")).expect("offer")
}

pub fn artifact() -> OfferArtifact {
    OfferArtifact::new("tar.gz", vec!["https://x/a.tar.gz".to_owned()], sha(1), 10)
        .expect("artifact")
}

pub fn release(version: &str) -> OfferRelease {
    OfferRelease::new(version, None, false, Texts::default(), vec![artifact()]).expect("release")
}

pub fn screenshot() -> OfferScreenshot {
    OfferScreenshot::new(
        "https://x/s.png",
        sha(2),
        "CC0-1.0",
        "made here",
        texts("Main"),
    )
    .expect("screenshot")
}

pub fn backends() -> Backends {
    let entries = vec![
        BackendEntry::new(Backend::Native, vec!["linux".to_owned()]).expect("entry"),
        BackendEntry::new(Backend::Wasm, Vec::new()).expect("entry"),
    ];
    let wasm = fs_format_package_catalog::WasmPart::new(
        sha(3),
        ContractVersion::new(1, 0).expect("version"),
    );
    Backends::new(entries, Some(wasm), None).expect("backends")
}

pub fn head(schema: Schema) -> CatalogHead {
    let (issued, expires) = if schema == Schema::One {
        (None, Some(Utc::from_millis(9000)))
    } else {
        (Some(Utc::from_millis(1000)), Some(Utc::from_millis(9000)))
    };
    CatalogHead::new(
        Serial::new(7),
        schema,
        issued,
        expires,
        Some("freesynergy".to_owned()),
    )
    .expect("head")
}

/// An offer with every part the builders know, for schema 3 except `replaces`.
pub fn full(name: &str) -> SoftwareOffer {
    let requirement = Requirement::new(
        id("other"),
        Some((fs_format_package_catalog::Compare::Ge, "1.2".to_owned())),
    )
    .expect("requirement");
    offer(name)
        .with_kind(OfferKind::Frontend)
        .expect("kind")
        .with_description(Texts::new(vec![(None, "A plain text.".to_owned())]).expect("plain"))
        .expect("description")
        .with_links(Some("MIT"), Some("https://x/"))
        .expect("links")
        .with_icon(Icon::new("https://x/i.png", sha(4)).expect("icon"))
        .with_media_types(vec!["text/plain".to_owned()])
        .expect("media")
        .with_requires(vec![requirement])
        .expect("requires")
        .with_releases(vec![release("1.0"), release("0.9")])
        .with_screenshots(vec![screenshot()])
        .expect("screenshots")
        .with_custom(vec![
            ("fs:format".to_owned(), "tar.gz".to_owned()),
            ("fs:fields.note".to_owned(), "title:text".to_owned()),
        ])
        .expect("custom")
        .with_backends(backends())
}

pub fn catalog(
    schema: Schema,
    offers: Vec<SoftwareOffer>,
) -> Result<Catalog, fs_format_package_catalog::BuildError> {
    Catalog::build(head(schema), offers, &CatalogLimits::default())
}
