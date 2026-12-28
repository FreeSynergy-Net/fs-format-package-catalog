//! Rows on the artifact format words: a format offer is the home of ONE word (`fs:artifact-format`), and an artifact word with no trusted
//! format offer in the same catalog value is unknown, never passed through.

mod common;

use common::{artifact, catalog, component, read};
use fs_format_package_catalog::{
    ARTIFACT_FORMAT_KEY, ArtifactFormatWord, Field, LeftOutReason, SoftwareOffer,
    UnknownArtifactFormat,
};

fn format_offer(id: &str, word: Option<&str>) -> String {
    let word = word.map_or_else(String::new, |w| {
        format!("<value key=\"{ARTIFACT_FORMAT_KEY}\">{w}</value>")
    });
    component(
        id,
        &format!("<custom><value key=\"fs:kind\">format</value>{word}</custom>"),
    )
}

/// A program offer `a` with one release and one artifact in the default format (`tar.gz`), or the format `word` on the artifact.
fn program(word: Option<&str>) -> String {
    let mut one = artifact();
    if let Some(word) = word {
        one = one.replace("<artifact ", &format!("<artifact fs-format=\"{word}\" "));
    }
    component(
        "a",
        &format!(
            "<releases><release version=\"1.0\" date=\"2026-01-01\"><artifacts>{one}</artifacts></release></releases>"
        ),
    )
}

fn good(body: &str) -> String {
    catalog("fs-serial=\"7\" fs-expires=\"9\"", body)
}

#[test]
fn the_word_is_a_plain_word() {
    for ok in ["rpm", "tar.gz", "deb", "x-1_2"] {
        assert!(ArtifactFormatWord::parse(ok).is_some(), "{ok}");
    }
    for bad in ["", "1rpm", "rpm file", "../x", &"a".repeat(65), "RPM\n"] {
        assert!(ArtifactFormatWord::parse(bad).is_none(), "{bad:?}");
    }
}

#[test]
fn a_format_offer_is_the_home_of_its_word_and_an_artifact_with_it_is_known() {
    let xml = good(&format!(
        "{}{}",
        format_offer("fs-format-tar", Some("tar.gz")),
        program(None)
    ));
    let catalog = read(&xml).expect("reads");
    assert_eq!(catalog.left_out, []);
    let home = catalog
        .offers
        .iter()
        .find(|o| o.id.as_str() == "fs-format-tar");
    assert_eq!(
        home.and_then(SoftwareOffer::artifact_format)
            .map(|w| w.to_string()),
        Some("tar.gz".to_owned())
    );
    assert!(
        catalog
            .unknown_artifact_formats(&catalog.artifact_format_homes())
            .is_empty()
    );
}

#[test]
fn an_artifact_word_without_a_format_offer_is_unknown_and_named() {
    let xml = good(&format!(
        "{}{}",
        format_offer("fs-format-tar", Some("tar.gz")),
        program(Some("rpm"))
    ));
    let catalog = read(&xml).expect("reads");
    let unknown = catalog.unknown_artifact_formats(&catalog.artifact_format_homes());
    assert_eq!(unknown.len(), 1);
    let one: &UnknownArtifactFormat = &unknown[0];
    assert_eq!(
        (
            one.offer.as_str(),
            one.release,
            one.artifact,
            one.word.as_str()
        ),
        ("a", 0, 0, "rpm")
    );
}

#[test]
fn the_homes_given_decide_and_no_home_means_every_artifact_is_unknown() {
    let xml = good(&format!(
        "{}{}",
        format_offer("fs-format-tar", Some("tar.gz")),
        program(None)
    ));
    let catalog = read(&xml).expect("reads");
    // no home passed (the consumer did not trust this snapshot): nothing is known, a word is never passed through
    assert_eq!(catalog.unknown_artifact_formats(&[]).len(), 1);
    // the homes of ANOTHER catalog value decide, not the offers of this file
    let elsewhere = [ArtifactFormatWord::parse("rpm").expect("a word")];
    assert_eq!(catalog.unknown_artifact_formats(&elsewhere).len(), 1);
    let own = [ArtifactFormatWord::parse("tar.gz").expect("a word")];
    assert_eq!(catalog.unknown_artifact_formats(&own), []);
    // the file's own `origin` attribute is never read: the same file, whatever it says about itself
    let foreign = xml.replace("origin=\"freesynergy\"", "origin=\"somebody-else\"");
    let read_foreign = read(&foreign).expect("reads");
    assert_eq!(
        read_foreign.artifact_format_homes(),
        catalog.artifact_format_homes()
    );
}

#[test]
fn a_format_offer_without_a_usable_word_is_left_out_whole() {
    for word in [None, Some("1bad"), Some("a b"), Some("")] {
        let catalog = read(&good(&format_offer("fs-format-x", word))).expect("reads");
        assert_eq!(catalog.offers, [], "{word:?}");
        let reasons: Vec<_> = catalog
            .left_out
            .iter()
            .map(|l| (l.place.field, l.reason))
            .collect();
        assert_eq!(
            reasons,
            [(Field::ArtifactFormat, LeftOutReason::FormatOfferWithoutWord)],
            "{word:?}"
        );
    }
}

#[test]
fn an_offer_that_is_no_format_and_carries_the_word_is_left_out_whole() {
    let carrying = component(
        "a",
        &format!("<custom><value key=\"{ARTIFACT_FORMAT_KEY}\">rpm</value></custom>"),
    );
    let catalog = read(&good(&carrying)).expect("reads");
    assert_eq!(catalog.offers, []);
    assert_eq!(
        catalog
            .left_out
            .iter()
            .map(|l| l.reason)
            .collect::<Vec<_>>(),
        [LeftOutReason::WordOnNonFormatOffer]
    );
}

#[test]
fn one_home_per_word_the_first_counts_and_the_second_is_left_out() {
    let xml = good(&format!(
        "{}{}{}",
        format_offer("fs-format-one", Some("rpm")),
        format_offer("fs-format-two", Some("rpm")),
        format_offer("fs-format-three", Some("deb")),
    ));
    let catalog = read(&xml).expect("reads");
    let ids: Vec<_> = catalog.offers.iter().map(|o| o.id.as_str()).collect();
    assert_eq!(ids, ["fs-format-one", "fs-format-three"]);
    assert_eq!(
        catalog
            .left_out
            .iter()
            .map(|l| l.reason)
            .collect::<Vec<_>>(),
        [LeftOutReason::FormatWordHeldTwice]
    );
}
