//! Rows on what the builders of an offer and of the head refuse (names, custom values, kind, relations, links, instants), each with a twin
//! that is accepted.

mod common;

use common::built::{id, offer, sha, texts};
use fs_core_time::Utc;
use fs_format_package_catalog::{
    BuildError, CatalogHead, Icon, MAX_REPLACED, MAX_SCREENSHOTS, OfferKind, Replaced, Requirement,
    Schema, Serial, SoftwareOffer, Texts,
};

fn pair(language: Option<&str>, text: &str) -> Vec<(Option<String>, String)> {
    vec![(language.map(str::to_owned), text.to_owned())]
}

#[test]
fn a_name_and_a_summary_need_content() {
    let blank = Texts::new(pair(None, "")).expect("texts");
    assert_eq!(Texts::new(pair(None, "  ")), Err(BuildError::NotPlainText));
    assert_eq!(
        SoftwareOffer::new(id("a"), blank.clone(), texts("s")).err(),
        Some(BuildError::BlankText)
    );
    assert_eq!(
        SoftwareOffer::new(id("a"), texts("t"), blank).err(),
        Some(BuildError::BlankText)
    );
    assert!(SoftwareOffer::new(id("a"), texts("t"), texts("s")).is_ok());
}

#[test]
fn custom_values_keep_the_readers_keys_and_the_declared_part() {
    let custom = |pairs: &[(&str, &str)]| {
        offer("a").with_custom(
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        )
    };
    for key in [
        "requires/id",
        "fs:backends",
        "fs:platforms.native",
        "fs:wasm-digest",
        "fs:needs-native",
        "fs:platform-ready.x",
    ] {
        assert_eq!(
            custom(&[(key, "x")]).err(),
            Some(BuildError::ReservedKey),
            "{key}"
        );
    }
    assert_eq!(
        custom(&[("fs:maker", "a"), ("fs:maker", "b")]).err(),
        Some(BuildError::RepeatedKey)
    );
    assert_eq!(
        custom(&[("fs:fields.note", "title")]).err(),
        Some(BuildError::DeclaredRefused)
    );
    assert_eq!(
        custom(&[("fs:uses.m", "a b")]).err(),
        Some(BuildError::DeclaredRefused)
    );
    assert!(
        custom(&[
            ("fs:maker", "a"),
            ("fs:fields.note", "title:text"),
            ("fs:uses.m", "k")
        ])
        .is_ok()
    );
    let built = custom(&[("fs:fields.note", "title:text")]).expect("custom");
    assert_eq!(built.declared.kinds[0].fields[0].basic, "text");
}

#[test]
fn the_kind_lives_in_fs_kind_and_cannot_disagree_with_it() {
    let kind = offer("a").with_kind(OfferKind::Theme).expect("kind");
    assert_eq!(kind.custom_value("fs:kind"), Some("theme"));
    assert_eq!(
        kind.clone()
            .with_custom(vec![("fs:kind".to_owned(), "server".to_owned())])
            .err(),
        Some(BuildError::KindDisagrees)
    );
    assert_eq!(
        kind.clone()
            .with_custom(vec![])
            .expect("custom")
            .custom_value("fs:kind"),
        Some("theme"),
        "put back when missing"
    );
    assert!(
        kind.with_custom(vec![("fs:kind".to_owned(), "theme".to_owned())])
            .is_ok()
    );
    assert_eq!(
        offer("a").with_kind(OfferKind::Unreadable).err(),
        Some(BuildError::UnreadableKind)
    );
    assert_eq!(
        offer("a")
            .with_kind(OfferKind::Program)
            .expect("kind")
            .custom_value("fs:kind"),
        None
    );
    assert!(
        offer("a")
            .with_kind(OfferKind::Other("widget".to_owned()))
            .is_ok()
    );
}

#[test]
fn an_offer_does_not_require_or_replace_itself_nor_a_package_twice_nor_too_many() {
    let need = |name: &str| Requirement::new(id(name), None).expect("requirement");
    assert_eq!(
        offer("a").with_requires(vec![need("a")]).err(),
        Some(BuildError::SelfRequirement)
    );
    assert!(offer("a").with_requires(vec![need("b")]).is_ok());
    let row = |name: &str| Replaced::new(id(name), "1", None).expect("row");
    assert_eq!(
        offer("a").with_replaces(vec![row("a")]).err(),
        Some(BuildError::SelfReplaced)
    );
    assert_eq!(
        offer("a").with_replaces(vec![row("b"), row("b")]).err(),
        Some(BuildError::DoubledReplaced)
    );
    let names: Vec<_> = (0..=MAX_REPLACED)
        .map(|n| row(&format!("old{n}")))
        .collect();
    assert_eq!(
        offer("a").with_replaces(names.clone()).err(),
        Some(BuildError::TooMany {
            limit: MAX_REPLACED
        })
    );
    assert!(
        offer("a")
            .with_replaces(names[..MAX_REPLACED].to_vec())
            .is_ok()
    );
    let shots = vec![common::built::screenshot(); MAX_SCREENSHOTS + 1];
    assert_eq!(
        offer("a").with_screenshots(shots.clone()).err(),
        Some(BuildError::TooMany {
            limit: MAX_SCREENSHOTS
        })
    );
    assert!(
        offer("a")
            .with_screenshots(shots[..MAX_SCREENSHOTS].to_vec())
            .is_ok()
    );
}

#[test]
fn links_icons_media_types_and_screenshots_need_trimmed_content() {
    assert_eq!(
        offer("a").with_links(Some(" MIT"), None).err(),
        Some(BuildError::NotTrimmed)
    );
    assert_eq!(
        offer("a").with_links(None, Some("")).err(),
        Some(BuildError::BlankText)
    );
    assert!(
        offer("a")
            .with_links(Some("MIT"), Some("https://x"))
            .is_ok()
    );
    assert_eq!(
        Icon::new("https://x/i.png ", sha(1)).err(),
        Some(BuildError::NotTrimmed)
    );
    assert!(Icon::new("https://x/i.png", sha(1)).is_ok());
    assert_eq!(
        offer("a").with_media_types(vec![" a/b".to_owned()]).err(),
        Some(BuildError::NotTrimmed)
    );
    assert!(offer("a").with_media_types(vec!["a/b".to_owned()]).is_ok());
    let shot = |url: &str, license: &str, source: &str| {
        fs_format_package_catalog::OfferScreenshot::new(
            url,
            sha(2),
            license,
            source,
            Texts::default(),
        )
    };
    assert_eq!(shot("", "MIT", "x").err(), Some(BuildError::BlankText));
    assert_eq!(shot("u", " ", "x").err(), Some(BuildError::BlankText));
    assert_eq!(shot("u", "MIT", "x ").err(), Some(BuildError::NotTrimmed));
    assert!(shot("u", "MIT", "x").is_ok());
}

#[test]
fn the_head_holds_its_instants_and_its_freshness() {
    let at = |millis: i64| Some(Utc::from_millis(millis));
    let head =
        |schema, issued, expires| CatalogHead::new(Serial::new(1), schema, issued, expires, None);
    assert_eq!(
        head(Schema::One, None, at(1500)).err(),
        Some(BuildError::BadInstant),
        "not a whole second"
    );
    assert_eq!(
        head(Schema::One, None, at(-1000)).err(),
        Some(BuildError::BadInstant),
        "before 1970"
    );
    assert_eq!(
        head(Schema::One, None, at(253_402_300_800_000)).err(),
        Some(BuildError::BadInstant),
        "after year 9999"
    );
    assert!(head(Schema::One, None, at(253_402_300_799_000)).is_ok());
    assert_eq!(
        head(Schema::Two, None, at(2000)).err(),
        Some(BuildError::MissingFreshness)
    );
    assert_eq!(
        head(Schema::Three, at(1000), None).err(),
        Some(BuildError::MissingFreshness)
    );
    assert_eq!(
        head(Schema::Two, at(2000), at(2000)).err(),
        Some(BuildError::ExpiryNotAfterIssue)
    );
    assert_eq!(
        head(Schema::Two, at(3000), at(2000)).err(),
        Some(BuildError::ExpiryNotAfterIssue)
    );
    assert!(head(Schema::Two, at(1000), at(2000)).is_ok());
    assert!(
        head(Schema::One, None, None).is_ok(),
        "schema 1 may omit both"
    );
    assert!(
        head(Schema::One, at(3000), at(2000)).is_ok(),
        "schema 1 has no order rule"
    );
}
