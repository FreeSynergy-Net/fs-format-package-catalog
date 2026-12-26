//! Rows on the characters XML 1.0 cannot carry: the writer refuses each one in every text a caller can change in place, with
//! the reason `CharacterNotInXml` (the texts that only this crate can set are covered by rows inside the crate), and the reader
//! never hands such a character to the writer.

mod common;

use common::writing::{example, limits, round_trip};
use fs_format_package_catalog::{Catalog, ParseError, WriteError, WriteRefusal, parse, write};

const BAD: [char; 5] = ['\u{1}', '\u{1F}', '\u{B}', '\u{FFFE}', '\u{FFFF}'];

fn refused(catalog: &Catalog) -> Option<WriteRefusal> {
    match write(catalog, &limits()) {
        Err(WriteError::Refused { reason, .. }) => Some(reason),
        Err(other) => panic!("another error: {other:?}"),
        Ok(_) => None,
    }
}

type Change = fn(&mut Catalog, &str);

fn places() -> Vec<(&'static str, Change)> {
    vec![
        ("a custom value", |c, t| {
            c.offers[0].custom.push(("fs:other".into(), t.into()));
        }),
        ("a custom key", |c, t| {
            c.offers[0].custom.push((format!("fs:{t}"), "x".into()));
        }),
        ("the licence", |c, t| c.offers[0].license = Some(t.into())),
        ("the homepage", |c, t| c.offers[0].homepage = Some(t.into())),
        ("a media type", |c, t| {
            c.offers[0].media_types.push(t.into());
        }),
        ("a location", |c, t| {
            c.offers[0].releases[0].artifacts[0]
                .locations
                .push(t.into());
        }),
        ("a signature", |c, t| {
            c.offers[0].releases[0].artifacts[0].signature = Some(t.into());
        }),
        ("a format", |c, t| {
            c.offers[0].releases[0].artifacts[0].format = t.into();
        }),
        ("a release version", |c, t| {
            c.offers[0].releases[0].version = t.into();
        }),
        ("the origin", |c, t| c.head.origin = Some(t.into())),
    ]
}

#[test]
fn every_character_xml_cannot_carry_is_refused_in_every_text_and_the_twin_with_a_plain_text_writes()
{
    for (name, change) in places() {
        let mut control = example();
        change(&mut control, "plain");
        let ok = write(&control, &limits());
        assert!(
            !matches!(
                ok,
                Err(WriteError::Refused {
                    reason: WriteRefusal::CharacterNotInXml,
                    ..
                })
            ),
            "control: {name} with a plain text is not refused for a character"
        );
        for bad in BAD {
            let mut catalog = example();
            change(&mut catalog, &format!("a{bad}b"));
            assert_eq!(
                refused(&catalog),
                Some(WriteRefusal::CharacterNotInXml),
                "{name} with U+{:04X}",
                u32::from(bad)
            );
        }
    }
}

#[test]
fn tab_line_feed_and_carriage_return_are_allowed_and_read_back() {
    let mut catalog = example();
    catalog.offers[0]
        .custom
        .push(("fs:tabbed".into(), "a\tb\nc\rd".into()));
    round_trip(&catalog);
}

#[test]
fn the_reader_refuses_such_a_character_so_it_never_reaches_the_writer() {
    let base = String::from_utf8(common::example_with_freshness()).expect("utf-8");
    let at = base.find("<summary>").expect("a summary") + "<summary>".len();
    for bad in BAD {
        let mut raw = base.clone();
        raw.insert(at, bad);
        assert!(
            matches!(
                parse(raw.as_bytes(), &limits()),
                Err(ParseError::NotXml { .. })
            ),
            "a raw U+{:04X} is refused by the reader",
            u32::from(bad)
        );
    }
    let mut reference = base.clone();
    reference.insert_str(at, "&#1;");
    assert!(
        matches!(
            parse(reference.as_bytes(), &limits()),
            Err(ParseError::NotXml { .. })
        ),
        "a character reference to U+0001 is refused too"
    );
    let mut allowed = base;
    allowed.insert_str(at, "&#9;");
    assert!(
        parse(allowed.as_bytes(), &limits()).is_ok(),
        "control: a reference to a tab is fine"
    );
}
