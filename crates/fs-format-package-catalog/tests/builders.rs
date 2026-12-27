//! Rows on the public builders: what is built is written and read back as the same value; the built catalog carries the digest
//! of its written bytes; what the builders refuse at catalog level is what the writer and the reader refuse.

mod common;

use common::built::{backends, catalog, full, head, offer, release, screenshot, sha};
use common::writing::{limits, read, round_trip};
use fs_format_package_catalog::{
    BuildError, Catalog, CatalogLimits, OfferArtifact, OfferRelease, Replaced, ReplacedKind,
    Schema, Sha256, SoftwareOffer, Texts, WriteError, WriteRefusal, write,
};

#[test]
fn a_built_catalog_is_written_and_read_back_as_the_same_value() {
    let built = catalog(Schema::Three, vec![full("a"), full("b")]).expect("builds");
    let bytes = round_trip(&built);
    let again = read(&bytes);
    assert_eq!(again.head, built.head);
    assert_eq!(again.offers, built.offers);
    assert_eq!(built.offers[0].screenshots.len(), 1);
    assert!(built.offers[0].backends.is_some());
    assert_eq!(
        built.digest,
        Sha256::of(&bytes),
        "the digest is that of the written bytes"
    );
}

#[test]
fn every_schema_builds_and_reads_back() {
    for schema in [Schema::One, Schema::Two] {
        let simple = full("a").with_custom(vec![]).expect("custom");
        let mut simple = simple
            .with_kind(fs_format_package_catalog::OfferKind::Program)
            .expect("kind");
        simple.backends = None;
        let built = catalog(schema, vec![simple]).expect("builds");
        round_trip(&built);
    }
}

#[test]
fn the_empty_catalog_and_the_smallest_offer_build() {
    round_trip(&catalog(Schema::One, vec![]).expect("empty"));
    round_trip(&catalog(Schema::One, vec![offer("a")]).expect("smallest"));
}

#[test]
fn only_the_first_screenshot_is_the_default_and_the_order_is_kept() {
    let second = fs_format_package_catalog::OfferScreenshot::new(
        "https://x/2.png",
        sha(9),
        "MIT",
        "here",
        Texts::default(),
    )
    .expect("second");
    let two = offer("a")
        .with_screenshots(vec![screenshot(), second.clone()])
        .expect("two");
    let built = catalog(Schema::One, vec![two]).expect("builds");
    let text = String::from_utf8(write(&built, &limits()).expect("writes")).expect("UTF-8");
    assert_eq!(text.matches("type=\"default\"").count(), 1);
    assert!(text.find("s.png").expect("first") < text.find("2.png").expect("second"));
    assert_eq!(read(text.as_bytes()).offers[0].screenshots[1], second);
}

#[test]
fn a_doubled_id_and_the_bounds_of_the_limits_refuse_and_the_twins_build() {
    assert_eq!(
        catalog(Schema::One, vec![offer("a"), offer("a")]).err(),
        Some(BuildError::DoubledId)
    );
    assert!(catalog(Schema::One, vec![offer("a"), offer("b")]).is_ok());
    let one = CatalogLimits::default().with_max_components(1);
    assert_eq!(
        Catalog::build(head(Schema::One), vec![offer("a"), offer("b")], &one).err(),
        Some(BuildError::TooMany { limit: 1 })
    );
    assert!(Catalog::build(head(Schema::One), vec![offer("a")], &one).is_ok());
    let short = CatalogLimits::default().with_max_text_bytes(8);
    assert!(
        matches!(
            Catalog::build(head(Schema::One), vec![], &short).err(),
            Some(BuildError::TextTooLong { limit: 8 })
        ),
        "the origin of eleven bytes is over eight"
    );
    assert!(
        Catalog::build(
            head(Schema::One),
            vec![],
            &CatalogLimits::default().with_max_text_bytes(11)
        )
        .is_ok()
    );
}

#[test]
fn what_only_a_later_schema_has_is_refused_by_the_writer_through_the_build() {
    let arch = artifact_with_arch();
    let with_arch = offer("a").with_releases(vec![arch]);
    let reason = |schema, offer| match catalog(schema, vec![offer]).err() {
        Some(BuildError::Unwritable(WriteError::Refused { reason, .. })) => Some(reason),
        _ => None,
    };
    assert_eq!(
        reason(Schema::One, with_arch.clone()),
        Some(WriteRefusal::NotInThisSchema)
    );
    assert!(catalog(Schema::Two, vec![with_arch]).is_ok());
    let with_backends = offer("a").with_backends(backends());
    assert_eq!(
        reason(Schema::Two, with_backends.clone()),
        Some(WriteRefusal::NotInThisSchema)
    );
    assert!(catalog(Schema::Three, vec![with_backends]).is_ok());
    let one_alone = offer("a").with_releases(vec![
        OfferRelease::new(
            "1",
            None,
            false,
            Texts::default(),
            vec![
                common::built::artifact()
                    .with_platform(Some("linux".to_owned()), None)
                    .expect("platform"),
            ],
        )
        .expect("release"),
    ]);
    assert_eq!(
        reason(Schema::Two, one_alone.clone()),
        Some(WriteRefusal::ArchPlatformUnpaired)
    );
    assert!(catalog(Schema::One, vec![one_alone]).is_ok());
}

fn artifact_with_arch() -> OfferRelease {
    let artifact: OfferArtifact = common::built::artifact()
        .with_platform(Some("linux".to_owned()), Some("x86_64".to_owned()))
        .expect("platform")
        .with_installed_size(99)
        .with_signature("https://x/a.asc");
    OfferRelease::new(
        "1.0",
        Some("2026-01-01".to_owned()),
        true,
        Texts::default(),
        vec![artifact],
    )
    .expect("release")
}

#[test]
fn a_replacing_offer_is_written_and_read_back_with_and_without_a_kind() {
    let rows = vec![
        Replaced::new(common::built::id("old"), "2.0", Some(ReplacedKind::App)).expect("row"),
        Replaced::new(common::built::id("older"), "1.2.3", None).expect("row"),
    ];
    let replacing = offer("a").with_replaces(rows.clone()).expect("replaces");
    for schema in [Schema::One, Schema::Two, Schema::Three] {
        let built = catalog(schema, vec![replacing.clone()]).expect("builds");
        let bytes = round_trip(&built);
        let text = String::from_utf8(bytes.clone()).expect("utf-8");
        assert!(
            text.contains("<id fs-below=\"2.0\" fs-kind=\"app\">old</id>"),
            "{text}"
        );
        assert!(text.contains("<id fs-below=\"1.2.3\">older</id>"), "{text}");
        assert_eq!(read(&bytes).offers[0].replaces, rows);
    }
}

#[test]
fn a_value_changed_by_hand_after_the_build_is_held_by_the_build_of_the_catalog() {
    let mut changed: SoftwareOffer = offer("a");
    changed.releases.push(release("1.0"));
    assert!(catalog(Schema::One, vec![changed.clone()]).is_ok());
    changed.releases[0].artifacts[0].locations.clear();
    assert!(
        catalog(Schema::One, vec![changed]).is_err(),
        "an artifact without a location does not read back"
    );
}

#[test]
fn a_caption_the_reader_would_change_is_refused_and_a_caption_over_the_bound_is_held_by_the_build()
{
    let caption = |text: &str| {
        fs_format_package_catalog::OfferScreenshot::new(
            "https://x/s.png",
            sha(2),
            "MIT",
            "here",
            Texts::new(vec![(None, text.to_owned())]).expect("texts"),
        )
        .expect("shot")
    };
    let with = |text: &str| {
        offer("a")
            .with_screenshots(vec![caption(text)])
            .expect("one")
    };
    assert_eq!(
        Texts::new(vec![(None, "a\u{1}b".to_owned())]),
        Err(BuildError::NotPlainText),
        "a control character is refused at the text, before the writer would"
    );
    assert!(catalog(Schema::One, vec![with("a b")]).is_ok());
    assert_eq!(
        Texts::new(vec![(None, "a\tb".to_owned())]),
        Err(BuildError::NotPlainText),
        "a tab in a caption does not read back as itself"
    );
    let tight = CatalogLimits::default().with_max_text_bytes(4);
    assert!(matches!(
        Catalog::build(head_without_origin(), vec![with("12345")], &tight).err(),
        Some(BuildError::Unwritable(WriteError::OverBound { .. }))
    ));
    assert!(
        Catalog::build(
            head_without_origin(),
            vec![with("1234")],
            &CatalogLimits::default().with_max_text_bytes(16)
        )
        .is_ok()
    );
}

fn head_without_origin() -> fs_format_package_catalog::CatalogHead {
    fs_format_package_catalog::CatalogHead::new(
        fs_format_package_catalog::Serial::new(1),
        Schema::One,
        None,
        None,
        None,
    )
    .expect("head")
}
