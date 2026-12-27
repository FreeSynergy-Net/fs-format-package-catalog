//! Rows on the two parts that are new to the value: `<screenshots>` and `<replaces>`, each refusal or left-out value with a
//! twin that is read.

mod common;

use common::{component, good, read};
use fs_format_package_catalog::{
    Field, LeftOutReason, MAX_REPLACED, MAX_SCREENSHOTS, ParseError, ReplacedKind,
};

const SHA: &str = "02084c5c594fff9bdfc150fc7b3a9f186e66f12c50b204157f8e442bc552f2a2";

fn shot(image: &str, captions: &str) -> String {
    format!("<screenshot>{image}{captions}</screenshot>")
}

fn image(attributes: &str) -> String {
    format!("<image type=\"source\" {attributes}>https://x/s.png</image>")
}

fn with_shots(inner: &str) -> String {
    good(&component(
        "a",
        &format!("<screenshots>{inner}</screenshots>"),
    ))
}

fn left(xml: &str) -> Vec<LeftOutReason> {
    read(xml)
        .expect("reads")
        .left_out
        .iter()
        .map(|l| l.reason)
        .collect()
}

fn usable() -> String {
    image(&format!(
        "fs-sha256=\"{SHA}\" fs-license=\"CC0-1.0\" fs-source=\"made here\""
    ))
}

#[test]
fn a_usable_screenshot_is_read_with_its_captions_and_the_first_is_the_default() {
    let captions = "<caption>Main</caption><caption xml:lang=\"de\">Haupt</caption>";
    let catalog = read(&with_shots(&format!(
        "{}{}",
        shot(&usable(), captions),
        shot(&usable(), "")
    )))
    .expect("reads");
    let shots = &catalog.offers[0].screenshots;
    assert_eq!(shots.len(), 2);
    assert_eq!(
        (
            shots[0].url.as_str(),
            shots[0].license.as_str(),
            shots[0].source.as_str()
        ),
        ("https://x/s.png", "CC0-1.0", "made here")
    );
    assert_eq!(shots[0].sha256.to_hex(), SHA);
    assert_eq!(shots[0].captions.exact(Some("de")), Some("Haupt"));
    assert_eq!(shots[0].captions.exact(None), Some("Main"));
    assert_eq!(catalog.left_out.len(), 0);
}

#[test]
fn a_screenshot_without_a_usable_source_image_is_left_out_by_name() {
    let bad_sha = image("fs-sha256=\"ABCD\" fs-license=\"x\" fs-source=\"y\"");
    let no_sha = image("fs-license=\"x\" fs-source=\"y\"");
    let no_license = image(&format!("fs-sha256=\"{SHA}\" fs-source=\"y\""));
    let blank_license = image(&format!(
        "fs-sha256=\"{SHA}\" fs-license=\"  \" fs-source=\"y\""
    ));
    let no_source = image(&format!("fs-sha256=\"{SHA}\" fs-license=\"x\""));
    let thumbnail = format!(
        "<image type=\"thumbnail\" fs-sha256=\"{SHA}\" fs-license=\"x\" fs-source=\"y\">https://x/t.png</image>"
    );
    for bad in [
        bad_sha,
        no_sha,
        no_license,
        blank_license,
        no_source,
        thumbnail,
        String::new(),
    ] {
        let xml = with_shots(&format!("{}{}", shot(&bad, ""), shot(&usable(), "")));
        assert_eq!(left(&xml), [LeftOutReason::ScreenshotNotUsable], "{bad}");
        assert_eq!(
            read(&xml).expect("reads").offers[0].screenshots.len(),
            1,
            "the good twin stays"
        );
    }
    assert_eq!(
        read(&with_shots("<screenshot/>")).expect("reads").left_out[0]
            .place
            .field,
        Field::Screenshot
    );
}

#[test]
fn the_screenshots_are_bounded() {
    let many = |count: usize| with_shots(&shot(&usable(), "").repeat(count));
    assert_eq!(
        read(&many(MAX_SCREENSHOTS)).expect("reads").offers[0]
            .screenshots
            .len(),
        MAX_SCREENSHOTS
    );
    assert!(matches!(
        read(&many(MAX_SCREENSHOTS + 1)),
        Err(ParseError::TooMany {
            limit: MAX_SCREENSHOTS,
            ..
        })
    ));
}

fn with_replaces(inner: &str) -> String {
    good(&component("a", &format!("<replaces>{inner}</replaces>")))
}

#[test]
fn replaced_rows_are_read_with_their_version_and_optional_kind() {
    let xml = with_replaces(
        "<id fs-below=\"2.0\" fs-kind=\"app\">old-one</id><id fs-below=\" 1.5 \">old-two</id><id fs-below=\"3\" fs-kind=\"data\">old-three</id>",
    );
    let catalog = read(&xml).expect("reads");
    let rows = &catalog.offers[0].replaces;
    assert_eq!(rows.len(), 3);
    assert_eq!(
        (rows[0].id.as_str(), rows[0].below.as_str(), rows[0].kind),
        ("old-one", "2.0", Some(ReplacedKind::App))
    );
    assert_eq!((rows[1].below.as_str(), rows[1].kind), ("1.5", None));
    assert_eq!(rows[2].kind, Some(ReplacedKind::Data));
    assert_eq!(catalog.left_out.len(), 0);
    assert_eq!(
        read(&good(&component("a", ""))).expect("reads").offers[0]
            .replaces
            .len(),
        0
    );
}

#[test]
fn a_replaced_row_that_is_no_row_is_left_out_by_name_and_its_twin_is_kept() {
    for (item, reason) in [
        ("<id>old</id>", LeftOutReason::ReplacedRowNotUsable),
        (
            "<id fs-below=\"\">old</id>",
            LeftOutReason::ReplacedRowNotUsable,
        ),
        (
            "<id fs-below=\"1\" fs-kind=\"App\">old</id>",
            LeftOutReason::ReplacedRowNotUsable,
        ),
        (
            "<id fs-below=\"1\" fs-kind=\"\">old</id>",
            LeftOutReason::ReplacedRowNotUsable,
        ),
        (
            "<id fs-below=\"1\">a b</id>",
            LeftOutReason::ReplacedRowNotUsable,
        ),
        ("<id fs-below=\"1\">a</id>", LeftOutReason::ReplacedSelf),
        (
            "<id fs-below=\"1\">good</id>",
            LeftOutReason::ReplacedRepeated,
        ),
    ] {
        let xml = with_replaces(&format!("<id fs-below=\"9\">good</id>{item}"));
        assert_eq!(left(&xml), [reason], "{item}");
        assert_eq!(
            read(&xml).expect("reads").offers[0].replaces.len(),
            1,
            "{item}"
        );
    }
}

#[test]
fn an_item_that_is_no_id_is_not_a_row_and_does_not_stop_the_others() {
    // The pilot reader takes only `<id>` items into the typed rows; this crate never sees any other item.
    let xml = with_replaces("<other fs-below=\"1\">old</other><id fs-below=\"9\">good</id>");
    let catalog = read(&xml).expect("reads");
    // This crate adds no loss of its own; what the pilot reader drops before this crate sees it is the pilot's to report.
    assert_eq!(catalog.left_out, []);
    assert_eq!(catalog.offers[0].replaces.len(), 1);
}

#[test]
fn other_attributes_of_a_replaced_id_do_not_stop_the_row_and_are_not_kept() {
    let xml = with_replaces("<id fs-below=\"2.0\" fs-kind=\"module\" note=\"x\">old</id>");
    let catalog = read(&xml).expect("reads");
    // This crate adds no loss of its own; the pilot reader keeps no extra attribute and does not report that.
    assert_eq!(catalog.left_out, []);
    let rows = &catalog.offers[0].replaces;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].below, "2.0");
    assert_eq!(rows[0].kind, Some(ReplacedKind::Module));
}

#[test]
fn an_empty_replaced_id_never_reaches_the_rows() {
    let xml = with_replaces("<id fs-below=\"1\">  </id><id fs-below=\"2\">old</id>");
    let catalog = read(&xml).expect("reads");
    assert_eq!(catalog.offers[0].replaces.len(), 1);
    assert_eq!(catalog.offers[0].replaces[0].id.as_str(), "old");
}

#[test]
fn the_replaced_rows_are_bounded_and_several_elements_add_up() {
    let rows = |count: usize| {
        (0..count)
            .map(|n| format!("<id fs-below=\"1\">old{n}</id>"))
            .collect::<Vec<_>>()
            .concat()
    };
    assert_eq!(
        read(&with_replaces(&rows(MAX_REPLACED)))
            .expect("reads")
            .offers[0]
            .replaces
            .len(),
        MAX_REPLACED
    );
    assert!(matches!(
        read(&with_replaces(&rows(MAX_REPLACED + 1))),
        Err(ParseError::TooMany {
            limit: MAX_REPLACED,
            ..
        })
    ));
    let two = good(&component(
        "a",
        "<replaces><id fs-below=\"1\">x</id></replaces><replaces><id fs-below=\"2\">y</id></replaces>",
    ));
    assert_eq!(read(&two).expect("reads").offers[0].replaces.len(), 2);
}
