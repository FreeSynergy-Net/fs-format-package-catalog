//! Rows on what each builder refuses, each with a twin that is accepted; the same rule as the reader's, shown on the reader.

mod common;

use common::built::{artifact, backends, id, sha};
use common::read as xml;
use common::{component, good};
use fs_format_package_catalog::{
    Backend, BackendEntry, BuildError, Compare, ContractVersion, LeftOutReason, OfferRelease,
    Replaced, ReplacedKind, Requirement, Texts,
};

fn pair(language: Option<&str>, text: &str) -> Vec<(Option<String>, String)> {
    vec![(language.map(str::to_owned), text.to_owned())]
}

#[test]
fn language_tags_are_the_readers() {
    for bad in ["", "1de", "d e", "C", "ä"] {
        assert_eq!(
            Texts::new(pair(Some(bad), "x")),
            Err(BuildError::BadLanguage),
            "{bad:?}"
        );
    }
    for good in ["de", "pt_BR", "sr@latin", "zh-Hant"] {
        assert!(Texts::new(pair(Some(good), "x")).is_ok(), "{good}");
    }
    assert!(Texts::new(pair(None, "x")).is_ok());
}

#[test]
fn plain_texts_are_what_the_reader_gives_back() {
    for bad in ["a  b", "a\nb", " a", "a ", "a\tb"] {
        assert_eq!(
            Texts::new(pair(None, bad)),
            Err(BuildError::NotPlainText),
            "{bad:?}"
        );
    }
    for fine in ["a b", "", "a & b < c", "ünï"] {
        assert!(Texts::new(pair(None, fine)).is_ok(), "{fine:?}");
    }
    let reads = xml(&good(&component(
        "a",
        "<description><p>a  b\nc</p></description>",
    )))
    .expect("reads");
    assert!(
        reads.offers[0].description.is_plain(),
        "the reader squeezes what the builder refuses"
    );
}

#[test]
fn versions_follow_one_rule_for_releases_requirements_and_replaced_rows() {
    let long = "1".repeat(129);
    let top = "1".repeat(128);
    for bad in ["", "  ", long.as_str()] {
        let release = OfferRelease::new(bad, None, false, Texts::default(), vec![]);
        assert_eq!(release.err(), Some(BuildError::BadVersion), "{bad:?}");
        assert_eq!(
            Requirement::new(id("b"), Some((Compare::Ge, bad.to_owned()))).err(),
            Some(BuildError::BadVersion)
        );
        assert_eq!(
            Replaced::new(id("b"), bad, None).err(),
            Some(BuildError::BadVersion)
        );
    }
    assert_eq!(
        OfferRelease::new(" 1", None, false, Texts::default(), vec![]).err(),
        Some(BuildError::NotTrimmed)
    );
    assert_eq!(
        Requirement::new(id("b"), Some((Compare::Lt, "1 ".to_owned()))).err(),
        Some(BuildError::NotTrimmed)
    );
    assert!(OfferRelease::new(&top, None, false, Texts::default(), vec![]).is_ok());
    assert!(Requirement::new(id("b"), Some((Compare::Lt, top.clone()))).is_ok());
    assert!(Replaced::new(id("b"), &top, Some(ReplacedKind::Data)).is_ok());
    let on_the_reader = good(&component(
        "a",
        &format!("<releases><release version=\"{long}\"/><release version=\"{top}\"/></releases>"),
    ));
    let reasons: Vec<_> = xml(&on_the_reader)
        .expect("reads")
        .left_out
        .iter()
        .map(|l| l.reason)
        .collect();
    assert_eq!(reasons, [LeftOutReason::ReleaseWithoutVersion]);
}

#[test]
fn a_date_of_digits_is_a_timestamp_and_not_carried() {
    for bad in ["1700000000", "0", ""] {
        let made = OfferRelease::new("1", Some(bad.to_owned()), false, Texts::default(), vec![]);
        assert_eq!(made.err(), Some(BuildError::TimestampDate), "{bad:?}");
    }
    assert!(
        OfferRelease::new(
            "1",
            Some("2026-01-01".to_owned()),
            false,
            Texts::default(),
            vec![]
        )
        .is_ok()
    );
    let on_the_reader = good(&component(
        "a",
        "<releases><release version=\"1\" date=\"1700000000\"/></releases>",
    ));
    assert_eq!(
        xml(&on_the_reader).expect("reads").left_out[0].reason,
        LeftOutReason::TimestampDate
    );
}

#[test]
fn an_artifact_needs_a_location_and_plain_platform_words_beside_an_arch() {
    let sha = sha(1);
    assert_eq!(
        fs_format_package_catalog::OfferArtifact::new("tar.gz", vec![], sha, 1).err(),
        Some(BuildError::NoLocation)
    );
    let with = |platform: Option<&str>, arch: Option<&str>| {
        artifact().with_platform(platform.map(str::to_owned), arch.map(str::to_owned))
    };
    assert_eq!(
        with(None, Some("x86_64")).err(),
        Some(BuildError::ArchWithoutPlatform)
    );
    assert_eq!(
        with(Some("x86 64"), Some("x86_64")).err(),
        Some(BuildError::BadPlatformWord)
    );
    assert_eq!(
        with(Some("linux"), Some("x 86")).err(),
        Some(BuildError::BadPlatformWord)
    );
    assert!(with(Some("linux"), Some("x86_64")).is_ok());
    assert!(
        with(Some("x86_64-linux-gnu"), None).is_ok(),
        "schema 1 keeps one free platform text"
    );
    assert!(with(None, None).is_ok());
}

#[test]
fn backends_refuse_what_the_reader_leaves_the_package_out_for() {
    let native = || BackendEntry::new(Backend::Native, vec![]).expect("entry");
    let wasm = || BackendEntry::new(Backend::Wasm, vec![]).expect("entry");
    let part =
        fs_format_package_catalog::WasmPart::new(sha(3), ContractVersion::new(1, 0).expect("v"));
    assert_eq!(
        fs_format_package_catalog::Backends::new(vec![], None, None).err(),
        Some(BuildError::BadBackends)
    );
    assert_eq!(
        fs_format_package_catalog::Backends::new(vec![native(), native()], None, None).err(),
        Some(BuildError::BadBackends)
    );
    assert_eq!(
        fs_format_package_catalog::Backends::new(vec![wasm()], None, None).err(),
        Some(BuildError::BadBackends),
        "wasm without its part"
    );
    assert_eq!(
        fs_format_package_catalog::Backends::new(vec![native()], Some(part.clone()), None).err(),
        Some(BuildError::BadBackends),
        "a part without wasm"
    );
    assert!(fs_format_package_catalog::Backends::new(vec![wasm()], Some(part), None).is_ok());
    assert_eq!(backends().entries.len(), 2);
    let many: Vec<String> = (0..65).map(|n| format!("p{n}")).collect();
    for bad in [
        vec!["a b".to_owned()],
        vec!["a".to_owned(), "a".to_owned()],
        vec!["1a".to_owned()],
        many.clone(),
    ] {
        assert_eq!(
            BackendEntry::new(Backend::Native, bad).err(),
            Some(BuildError::BadWord)
        );
    }
    assert!(BackendEntry::new(Backend::Native, many[..64].to_vec()).is_ok());
    assert_eq!(ContractVersion::new(1_000_000_000, 0), None);
    assert!(ContractVersion::new(999_999_999, 0).is_some());
}
