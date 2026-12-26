//! Rows on the writer: write, then parse gives the same value; the output is deterministic and byte-stable; the escaping.

mod common;

use common::writing::{example, read, round_trip, written};
use fs_format_package_catalog::{Requires, Schema};

const REAL: &[u8] = include_bytes!("data/catalog.xml");
const SCHEMA_1_INPUT: &[u8] = include_bytes!("data/schema1.input.xml");
const SCHEMA_1_WRITTEN: &str = include_str!("data/schema1.written.xml");
const SCHEMA_2_WRITTEN: &str = include_str!("data/catalog.example.schema-2.written.xml");

#[test]
fn the_example_of_schema_two_round_trips_and_matches_its_fixture_byte_for_byte() {
    let bytes = round_trip(&example());
    assert_eq!(String::from_utf8(bytes).expect("UTF-8"), SCHEMA_2_WRITTEN);
}

/// The normalisations between the example of the catalog repository and the writer's output, each one a replacement applied
/// to the example; after them the two texts are equal. Everything else is the same text.
#[test]
fn the_example_equals_the_output_modulo_the_documented_normalisations() {
    let mut expected = String::from_utf8(common::example_with_freshness()).expect("UTF-8");
    let screenshots = expected.find("    <screenshots>").expect("screenshots");
    let end = expected.find("</screenshots>\n").expect("end") + "</screenshots>\n".len();
    // 1. the screenshots are not in the typed value: not written
    expected.replace_range(screenshots..end, "");
    // 2. the layout of the root: attribute order (version, origin, fs-serial, fs-expires, fs-schema, fs-issued)
    expected = expected.replace(
        "fs-schema=\"2\" fs-serial=\"0\" fs-issued=\"0\" fs-expires=\"1\">",
        "fs-serial=\"0\" fs-expires=\"1\" fs-schema=\"2\" fs-issued=\"0\">",
    );
    // 3. descriptions are plain in the value: the paragraphs of one language come out as one paragraph
    for (from, to) in [
        ("catalog format.</p><p>A second", "catalog format. A second"),
        (
            "Katalogformats.</p><p>Ein zweiter",
            "Katalogformats. Ein zweiter",
        ),
    ] {
        assert!(expected.contains(from));
        expected = expected.replace(from, to);
    }
    // 4. the order of the elements: `<provides>` after `<releases>` (the order of the pilot writer)
    let provides = "    <provides>\n      <mediatype>text/markdown</mediatype>\n      <mediatype>text/calendar</mediatype>\n    </provides>\n";
    assert!(expected.contains(provides));
    expected = expected.replacen(provides, "", 1);
    expected = expected.replacen(
        "    </releases>\n    <custom>",
        &format!("    </releases>\n{provides}    <custom>"),
        1,
    );
    // 5. the order of the artifact attributes: `platform`, the format and signature, then `arch`
    expected = expected.replace(
        "arch=\"x86_64\" platform=\"linux\"",
        "platform=\"linux\" arch=\"x86_64\"",
    );
    let deb = "platform=\"linux\" arch=\"x86_64\" fs-format=\"deb\" fs-signature=\"https://x/example-server/example-server_0.0.1-1_amd64.deb.asc\"";
    assert!(expected.contains(deb));
    expected = expected.replace(
        deb,
        "platform=\"linux\" fs-format=\"deb\" fs-signature=\"https://x/example-server/example-server_0.0.1-1_amd64.deb.asc\" arch=\"x86_64\"",
    );
    assert_eq!(SCHEMA_2_WRITTEN, expected);
}

#[test]
fn a_schema_one_catalog_is_stable_byte_for_byte() {
    let catalog = read(SCHEMA_1_INPUT);
    assert_eq!(catalog.head.schema, Schema::One);
    let bytes = round_trip(&catalog);
    assert_eq!(String::from_utf8(bytes).expect("UTF-8"), SCHEMA_1_WRITTEN);
    // the fixture itself is a fixed point
    assert_eq!(
        written(&read(SCHEMA_1_WRITTEN.as_bytes())),
        SCHEMA_1_WRITTEN.as_bytes()
    );
}

#[test]
fn the_real_catalog_round_trips() {
    let catalog = read(REAL);
    assert_eq!(catalog.offers.len(), 52);
    round_trip(&catalog);
}

#[test]
fn the_output_is_deterministic() {
    let catalog = example();
    assert_eq!(written(&catalog), written(&catalog));
}

#[test]
fn escaping_and_non_ascii_survive_a_round_trip() {
    let hostile = "a & b < c > d \" e ' f &amp; &lt;p&gt; ]]> ä ß 日本語 😀";
    let body = common::component(
        "esc",
        &format!(
            "<description><p>x</p></description><custom><value key=\"fs:maker\">{}</value></custom>",
            hostile
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        ),
    );
    let catalog = read(common::good(&body).as_bytes());
    assert_eq!(catalog.offers[0].custom_value("fs:maker"), Some(hostile));
    let bytes = round_trip(&catalog);
    let text = String::from_utf8(bytes).expect("UTF-8");
    assert!(
        !text.contains("a & b"),
        "an ampersand is never written bare"
    );
    assert!(text.contains("日本語 😀"), "non-ASCII is written as it is");
}

#[test]
fn a_text_in_a_description_is_escaped_inside_its_paragraph() {
    let xml = common::good(&common::component(
        "d",
        "<description><p>1 &lt; 2 &amp; 3 &gt; 2 \"q\" 'q'</p></description>",
    ));
    let catalog = read(xml.as_bytes());
    assert_eq!(
        catalog.offers[0].description.exact(None),
        Some("1 < 2 & 3 > 2 \"q\" 'q'")
    );
    let bytes = round_trip(&catalog);
    assert!(
        String::from_utf8(bytes)
            .expect("UTF-8")
            .contains("<p>1 &lt; 2 &amp; 3 &gt; 2")
    );
}

#[test]
fn empty_lists_and_an_empty_catalog_round_trip() {
    let empty = common::good("");
    let catalog = read(empty.as_bytes());
    assert_eq!(catalog.offers.len(), 0);
    round_trip(&catalog);
    let bare = common::good(&common::component("bare", ""));
    let catalog = read(bare.as_bytes());
    let offer = &catalog.offers[0];
    assert_eq!(
        (
            offer.releases.len(),
            offer.media_types.len(),
            offer.custom.len()
        ),
        (0, 0, 0)
    );
    assert_eq!(offer.requires, Requires::Listed(vec![]));
    round_trip(&catalog);
}
