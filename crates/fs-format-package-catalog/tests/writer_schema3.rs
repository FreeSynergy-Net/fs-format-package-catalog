//! Rows on the writer for schema 3: the backend values go out as custom keys in one fixed order, read back as the same value;
//! a value that schema 3 cannot hold is refused, each with a control twin.

mod common;

use common::schema3::{full, pairs};
use common::writing::{limits, read, round_trip};
use fs_format_package_catalog::{Backends, Schema, WriteError, WriteRefusal, write};

fn refused(catalog: &fs_format_package_catalog::Catalog) -> Option<WriteRefusal> {
    match write(catalog, &limits()) {
        Err(WriteError::Refused { reason, .. }) => Some(reason),
        Err(other) => panic!("another error: {other:?}"),
        Ok(_) => None,
    }
}

fn backends_of(catalog: &mut fs_format_package_catalog::Catalog) -> &mut Backends {
    catalog.offers[0].backends.as_mut().expect("backends")
}

#[test]
fn a_complete_schema_three_catalog_round_trips_with_its_keys_in_one_order() {
    let mut values = full();
    // the order in the file differs from the order of the writer; the value is the same
    values.reverse();
    let catalog = read(pairs(&values).as_bytes());
    assert!(catalog.offers[0].backends.is_some());
    let text = String::from_utf8(round_trip(&catalog)).expect("UTF-8");
    let digest = common::schema3::DIGEST;
    let expected = format!(
        "      <value key=\"fs:backends\">wasm, native, remote, data</value>\n      <value key=\"fs:platforms.wasm\">ios, linux</value>\n      <value key=\"fs:platforms.native\">linux, windows</value>\n      <value key=\"fs:wasm-digest\">{digest}</value>\n      <value key=\"fs:wasm-contract\">1.2</value>\n      <value key=\"fs:remote-contract\">1.0</value>\n      <value key=\"fs:remote-needs-server\">true</value>\n"
    );
    assert!(text.contains(&expected), "{text}");
    assert!(text.contains("fs-schema=\"3\""));
}

#[test]
fn schema_three_values_are_refused_below_schema_three_and_their_twin_writes() {
    let mut catalog = read(pairs(&full()).as_bytes());
    assert_eq!(refused(&catalog), None, "control: schema 3 writes");
    catalog.head.schema = Schema::Two;
    assert_eq!(refused(&catalog), Some(WriteRefusal::NotInThisSchema));
    catalog.offers[0].backends = None;
    assert_eq!(refused(&catalog), None, "control: no backends, schema 2");
}

#[test]
fn backends_that_would_not_read_back_are_refused_and_their_twins_write() {
    let control = read(pairs(&full()).as_bytes());
    let mut no_part = control.clone();
    backends_of(&mut no_part).wasm = None;
    assert_eq!(refused(&no_part), Some(WriteRefusal::BackendsNotWritable));
    let mut stray = control.clone();
    backends_of(&mut stray).remote = None;
    assert_eq!(refused(&stray), Some(WriteRefusal::BackendsNotWritable));
    let mut empty = control.clone();
    backends_of(&mut empty).entries.clear();
    assert_eq!(refused(&empty), Some(WriteRefusal::BackendsNotWritable));
    assert_eq!(refused(&control), None);
}
