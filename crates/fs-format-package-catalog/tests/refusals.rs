//! Each refusal of a whole catalog, with its place. Rows on a check with a parameter (the size) have a mutant twin (the
//! same bytes pass with the check raised); the other rows have a control twin (the same file with the one fault removed
//! passes), so the refusal is proven to come from that fault.

mod common;

use common::{catalog, component, good, read, read_with};
use fs_format_package_catalog::{CatalogLimits, Field, ParseError, Place};

fn at(component: usize, id: Option<&str>, field: Field) -> Place {
    Place {
        component: Some(component),
        id: id.map(str::to_owned),
        field,
    }
}

#[test]
fn too_big_is_refused_unread_and_its_mutant_passes() {
    let xml = good(&component("a", ""));
    let small = CatalogLimits::default().with_max_bytes(xml.len() - 1);
    assert_eq!(
        read_with(&xml, &small),
        Err(ParseError::TooBig {
            bytes: xml.len(),
            limit: xml.len() - 1
        })
    );
    assert!(
        read_with(&xml, &small.with_max_bytes(xml.len())).is_ok(),
        "mutant: the limit at the size passes"
    );
    let above_ceiling = CatalogLimits::default().with_max_bytes(usize::MAX);
    assert!(matches!(
        read_with(&xml, &above_ceiling),
        Err(ParseError::TooBig { .. })
    ));
}

#[test]
fn not_utf8_and_not_xml_are_refused() {
    let mut bytes = good(&component("a", "")).into_bytes();
    bytes[60] = 0xff;
    let refused = fs_format_package_catalog::parse(&bytes, &CatalogLimits::default());
    assert_eq!(refused, Err(ParseError::NotUtf8 { valid_up_to: 60 }));
    assert!(matches!(
        read("<components"),
        Err(ParseError::NotXml { .. })
    ));
    assert!(matches!(
        read("<other fs-serial=\"1\"/>"),
        Err(ParseError::NotXml { .. })
    ));
    let doctype = format!("<!DOCTYPE components [<!ENTITY x \"y\">]>{}", good(""));
    assert!(matches!(read(&doctype), Err(ParseError::NotXml { .. })));
}

#[test]
fn serial_rows_and_controls() {
    assert_eq!(read(&catalog("", "")), Err(ParseError::NoSerial));
    let not_a_number = ParseError::NotANumber {
        attribute: "fs-serial",
    };
    assert_eq!(
        read(&catalog("fs-serial=\"x\"", "")),
        Err(not_a_number.clone())
    );
    assert_eq!(
        read(&catalog("fs-serial=\"18446744073709551616\"", "")),
        Err(not_a_number.clone())
    );
    assert_eq!(read(&catalog("fs-serial=\"-1\"", "")), Err(not_a_number));
    let expires = ParseError::NotANumber {
        attribute: "fs-expires",
    };
    assert_eq!(
        read(&catalog("fs-serial=\"1\" fs-expires=\"soon\"", "")),
        Err(expires)
    );
    let control = read(&catalog("fs-serial=\"18446744073709551615\"", ""))
        .expect("control: the largest serial");
    assert_eq!(
        (control.head.serial.get(), control.head.expires),
        (u64::MAX, None)
    );
}

#[test]
fn unknown_schema_is_refused_and_known_ones_read() {
    for written in ["4", "0", "x", " 2", "02", ""] {
        let xml = catalog(&format!("fs-serial=\"1\" fs-schema=\"{written}\""), "");
        assert_eq!(
            read(&xml),
            Err(ParseError::UnknownSchema {
                written: written.to_owned()
            }),
            "{written:?}"
        );
    }
    let long = catalog(
        &format!("fs-serial=\"1\" fs-schema=\"{}\"", "9".repeat(100)),
        "",
    );
    assert_eq!(
        read(&long),
        Err(ParseError::UnknownSchema {
            written: "9".repeat(32)
        })
    );
    for known in ["1", "2", "3"] {
        assert!(
            read(&catalog(
                &format!("fs-serial=\"1\" fs-schema=\"{known}\" fs-issued=\"1\" fs-expires=\"2\""),
                ""
            ))
            .is_ok(),
            "control {known}"
        );
    }
}

#[test]
fn a_component_without_id_or_with_a_bad_id_is_refused() {
    let no_id = good(&format!(
        "{}<component><name>N</name><summary>S</summary></component>",
        component("a", "")
    ));
    let place = Place {
        component: Some(1),
        id: None,
        field: Field::Component,
    };
    assert_eq!(read(&no_id), Err(ParseError::ComponentUnreadable { place }));
    for bad in ["-x", "a b", "a/b"] {
        assert_eq!(
            read(&good(&component(bad, ""))),
            Err(ParseError::BadId {
                place: at(0, None, Field::Id)
            })
        );
    }
    assert!(
        read(&good(&component("x", ""))).is_ok(),
        "control: a plain id"
    );
}

#[test]
fn a_doubled_id_is_refused_and_its_control_passes() {
    let doubled = good(&[component("a", ""), component("b", ""), component("a", "")].concat());
    let refusal = ParseError::DoubledId {
        place: at(2, Some("a"), Field::Id),
        first: 0,
    };
    assert_eq!(read(&doubled), Err(refusal));
    let control = good(&[component("a", ""), component("b", ""), component("c", "")].concat());
    assert_eq!(read(&control).map(|c| c.offers.len()), Ok(3));
}

#[test]
fn a_missing_title_or_summary_is_refused() {
    let no_name = good("<component><id>a</id><summary>S</summary></component>");
    assert_eq!(
        read(&no_name),
        Err(ParseError::MissingField {
            place: at(0, Some("a"), Field::Title)
        })
    );
    let blank_summary =
        good("<component><id>a</id><name>N</name><summary>  </summary></component>");
    assert_eq!(
        read(&blank_summary),
        Err(ParseError::MissingField {
            place: at(0, Some("a"), Field::Summary)
        })
    );
    let control = good("<component><id>a</id><name>N</name><summary>S</summary></component>");
    assert!(read(&control).is_ok());
}

#[test]
fn a_bad_language_tag_is_refused() {
    let xml = good(&component(
        "a",
        "<description xml:lang=\"d e\"><p>x</p></description>",
    ));
    assert_eq!(
        read(&xml),
        Err(ParseError::BadLanguage {
            place: at(0, Some("a"), Field::Description)
        })
    );
    let control = good(&component(
        "a",
        "<description xml:lang=\"pt_BR\"><p>x</p></description>",
    ));
    assert!(read(&control).is_ok());
}
