//! Values left out while the offer stays, each with its reason; each row has its control (the good value is kept).

mod common;

use common::{artifact, component, good, read};
use fs_format_package_catalog::{Compare, Field, LeftOutReason, OfferKind, Requires};

fn reasons(xml: &str) -> Vec<(Field, LeftOutReason)> {
    let catalog = read(xml).expect("the catalog reads");
    catalog
        .left_out
        .iter()
        .map(|l| (l.place.field, l.reason))
        .collect()
}

fn releases(inner: &str) -> String {
    good(&component("a", &format!("<releases>{inner}</releases>")))
}

#[test]
fn a_release_without_version_and_a_timestamp_date() {
    let xml = releases(
        "<release date=\"2026-01-01\"/><release version=\"1\" date=\"1700000000\"/><release version=\"2\" date=\"2026-02-02\"/>",
    );
    assert_eq!(
        reasons(&xml),
        [
            (Field::Release, LeftOutReason::ReleaseWithoutVersion),
            (Field::Release, LeftOutReason::TimestampDate)
        ]
    );
    let offer = &read(&xml).expect("reads").offers[0];
    assert_eq!(offer.releases.len(), 2);
    assert_eq!(offer.releases[0].date, None);
    assert_eq!(offer.releases[1].date.as_deref(), Some("2026-02-02"));
}

#[test]
fn unusable_artifacts_are_left_out() {
    let good_one = artifact();
    let source = good_one.replace("type=\"binary\"", "type=\"source\"");
    let no_location = good_one.replace("<location>https://x/a.tar.gz</location>", "");
    let bad_sha = good_one.replace(&"ab".repeat(32), &"AB".repeat(32));
    let spaced_sha = good_one.replace(
        &"ab".repeat(32),
        &format!("{} {}", "ab".repeat(16), "ab".repeat(15)),
    );
    let no_size = good_one.replace(
        "<size type=\"download\">10</size>",
        "<size type=\"download\">ten</size>",
    );
    let all = [
        good_one.as_str(),
        &source,
        &no_location,
        &bad_sha,
        &spaced_sha,
        &no_size,
    ]
    .concat();
    let xml = releases(&format!(
        "<release version=\"1\"><artifacts>{all}</artifacts></release>"
    ));
    let reasons: Vec<LeftOutReason> = reasons(&xml).into_iter().map(|(_, r)| r).collect();
    assert_eq!(
        reasons,
        [
            LeftOutReason::SourceArtifact,
            LeftOutReason::ArtifactWithoutLocation,
            LeftOutReason::ArtifactWithoutSha256,
            LeftOutReason::ArtifactWithoutSha256,
            LeftOutReason::ArtifactWithoutSize
        ]
    );
    let kept = &read(&xml).expect("reads").offers[0].releases[0].artifacts;
    assert_eq!(kept.len(), 1, "control: the good artifact stays");
    assert_eq!(
        (kept[0].format.as_str(), kept[0].download_size),
        ("tar.gz", 10)
    );
}

#[test]
fn a_repeated_custom_key_keeps_the_first() {
    let xml = good(&component(
        "a",
        "<custom><value key=\"fs:kind\">component</value><value key=\"fs:kind\">program</value><value key=\"requires/id\">x</value></custom>",
    ));
    assert_eq!(
        reasons(&xml),
        [
            (Field::Custom, LeftOutReason::RepeatedCustomKey),
            (Field::Custom, LeftOutReason::ReservedKey)
        ]
    );
    let offer = &read(&xml).expect("reads").offers[0];
    assert_eq!(offer.custom_value("fs:kind"), Some("component"));
    assert_eq!(offer.kind, OfferKind::Component);
}

#[test]
fn declared_parts_parse_whole_or_not_at_all() {
    let declare = |values: &str| good(&component("a", &format!("<custom>{values}</custom>")));
    let fine = declare(
        "<value key=\"fs:fields.Note\">title:text, due:dateTime</value><value key=\"fs:uses.people\">Person</value>",
    );
    assert_eq!(reasons(&fine), []);
    let declared = read(&fine).expect("reads").offers[0].declared.clone();
    assert_eq!(
        (
            declared.kinds[0].fields.len(),
            declared.uses[0].kinds.clone()
        ),
        (2, vec!["Person".to_owned()])
    );
    for bad in [
        "<value key=\"fs:fields.Note\">title:text,due</value>",
        "<value key=\"fs:fields.No te\">title:text</value>",
        "<value key=\"fs:uses.people\">Person, 1x</value>",
    ] {
        let xml = declare(&format!("<value key=\"fs:uses.files\">File</value>{bad}"));
        assert_eq!(
            reasons(&xml),
            [(Field::Declared, LeftOutReason::DeclaredRefused)],
            "{bad}"
        );
        assert!(
            read(&xml).expect("reads").offers[0].declared.is_empty(),
            "never a half list: {bad}"
        );
    }
}

#[test]
fn requirements_are_carried_or_marked_not_carried() {
    let needs = |items: &str| good(&component("a", &format!("<requires>{items}</requires>")));
    let fine = needs(
        "<id>b</id><id version=\"1.2\">c</id><id version=\"2\" compare=\"lt\">d</id><memory>2048</memory>",
    );
    let Requires::Listed(list) = read(&fine).expect("reads").offers[0].requires.clone() else {
        panic!("carried");
    };
    assert_eq!(list.len(), 3);
    assert_eq!(list[1].version, Some((Compare::Ge, "1.2".to_owned())));
    assert_eq!(list[2].version, Some((Compare::Lt, "2".to_owned())));
    for bad in [
        "<id>a</id>",
        "<id>-b</id>",
        "<id compare=\"ge\">b</id>",
        "<id version=\"1\" compare=\"about\">b</id>",
    ] {
        let xml = needs(bad);
        assert_eq!(
            reasons(&xml),
            [(Field::Requires, LeftOutReason::RequirementRefused)],
            "{bad}"
        );
        assert_eq!(
            read(&xml).expect("reads").offers[0].requires,
            Requires::NotCarried
        );
    }
}

/// The pilot reader trims the TEXT of `<checksum>` before this crate sees it, so white space around an artifact checksum
/// never reaches the check here (a card for the pilot, CHECKLIST.md item 12). White space inside it is still a bad hash
/// (row above), and an icon attribute is not trimmed by anybody (row in `freshness.rs`).
#[test]
fn white_space_around_an_artifact_checksum_is_already_trimmed_by_the_pilot_reader() {
    let sha = "ab".repeat(32);
    let spaced = artifact().replace(&sha, &format!(" \n{sha}\t "));
    let xml = releases(&format!(
        "<release version=\"1\"><artifacts>{spaced}</artifacts></release>"
    ));
    let catalog = read(&xml).expect("reads");
    assert_eq!(catalog.left_out, []);
    assert_eq!(
        catalog.offers[0].releases[0].artifacts[0].sha256.to_hex(),
        sha
    );
}
