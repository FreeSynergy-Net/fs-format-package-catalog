//! Rows on what the writer refuses: each refusal with its control twin.

mod common;

use common::writing::{example, limits};
use fs_core_time::Utc;
use fs_format_package_catalog::{
    Catalog, OfferKind, Place, Requires, Schema, WriteError, WriteRefusal, write,
};

fn refused(catalog: &Catalog) -> Option<WriteRefusal> {
    match write(catalog, &limits()) {
        Err(WriteError::Refused { reason, .. }) => Some(reason),
        Err(other) => panic!("another error: {other:?}"),
        Ok(_) => None,
    }
}

#[test]
fn every_refusal_of_the_writer_has_a_control_twin() {
    let control = example();
    assert_eq!(refused(&control), None, "control: the example writes");
    let mut kind = control.clone();
    kind.offers[0].kind = OfferKind::Server;
    assert_eq!(refused(&kind), Some(WriteRefusal::KindDisagrees));
    let mut blank = control.clone();
    blank.offers[0].title = fs_format_package_catalog::Texts::default();
    assert_eq!(refused(&blank), Some(WriteRefusal::BlankTitleOrSummary));
    let mut carried = control.clone();
    carried.offers[0].requires = Requires::NotCarried;
    assert_eq!(
        refused(&carried),
        Some(WriteRefusal::RequirementsNotCarried)
    );
    let mut unpaired = control.clone();
    unpaired.offers[0].releases[0].artifacts[0].arch = None;
    assert_eq!(refused(&unpaired), Some(WriteRefusal::ArchPlatformUnpaired));
    let mut older = control.clone();
    older.head.schema = Schema::One;
    older.head.issued = None;
    assert_eq!(
        refused(&older),
        Some(WriteRefusal::NotInThisSchema),
        "arch is no part of schema 1"
    );
    let mut strange = control.clone();
    strange.offers[0].custom.retain(|(k, _)| k != "fs:kind");
    strange.offers[0]
        .custom
        .push(("fs:kind".into(), "ä b".into()));
    strange.offers[0].kind = OfferKind::Unreadable;
    assert_eq!(refused(&strange), Some(WriteRefusal::UnreadableKind));
}

#[test]
fn an_instant_that_is_not_whole_seconds_is_refused_and_its_twin_passes() {
    let mut catalog = example();
    catalog.head.expires = Some(Utc::from_millis(1000));
    assert!(write(&catalog, &limits()).is_ok(), "control: whole seconds");
    catalog.head.expires = Some(Utc::from_millis(1500));
    assert_eq!(write(&catalog, &limits()), Err(WriteError::NotWholeSeconds));
    catalog.head.expires = Some(Utc::from_millis(-1000));
    assert_eq!(write(&catalog, &limits()), Err(WriteError::NotWholeSeconds));
}

#[test]
fn the_error_names_its_place() {
    let mut catalog = example();
    catalog.offers[1].kind = OfferKind::Theme;
    let Err(WriteError::Refused { place, .. }) = write(&catalog, &limits()) else {
        panic!("refused");
    };
    assert_eq!(
        place,
        Place {
            component: Some(1),
            id: Some("example-server".into()),
            field: fs_format_package_catalog::Field::Custom
        }
    );
}
