//! Rows on schema 3: the backend values of an offer (`fs:backends`, `fs:platforms.<backend>`, the wasm and remote parts). A
//! schema 1 or 2 file with one is refused whole; in a schema 3 file a package that does not read is left out whole, with a
//! reason. Every refusal has a control twin (the good value passes). The derived flags are neither stored nor read.

mod common;

use common::read;
use common::schema3::{SHA, changed, full, pairs, with};
use fs_format_package_catalog::{
    Backend, ContractVersion, Field, LeftOutReason, ParseError, Schema, Sha256,
};

/// The reasons left out, as `(field, reason)`.
fn left_out(xml: &str) -> Vec<(Field, LeftOutReason)> {
    read(xml)
        .expect("reads")
        .left_out
        .iter()
        .map(|l| (l.place.field, l.reason))
        .collect()
}

fn ids(xml: &str) -> Vec<String> {
    read(xml)
        .expect("reads")
        .offers
        .iter()
        .map(|o| o.id.as_str().to_owned())
        .collect()
}

#[test]
fn a_complete_package_reads_into_typed_values() {
    let catalog = read(&pairs(&full())).expect("reads");
    assert_eq!(catalog.head.schema, Schema::Three);
    assert_eq!(catalog.left_out, []);
    let backends = catalog.offers[0].backends.as_ref().expect("backends");
    assert_eq!(
        backends.order().collect::<Vec<_>>(),
        [
            Backend::Wasm,
            Backend::Native,
            Backend::Remote,
            Backend::Data
        ],
        "the order of the package is kept"
    );
    assert_eq!(backends.platforms(Backend::Native), ["linux", "windows"]);
    assert_eq!(backends.platforms(Backend::Wasm), ["ios", "linux"]);
    assert_eq!(backends.platforms(Backend::Data), [] as [String; 0]);
    let wasm = backends.wasm.as_ref().expect("wasm part");
    assert_eq!(wasm.digest, Sha256::from_hex(&SHA.repeat(32)).expect("hex"));
    assert_eq!(wasm.contract, ContractVersion { major: 1, minor: 2 });
    let remote = backends.remote.as_ref().expect("remote part");
    assert_eq!(remote.contract.to_string(), "1.0");
    assert!(remote.needs_server);
    assert_eq!(
        catalog.offers[1].backends, None,
        "an offer without the keys has none"
    );
    let keys: Vec<&str> = catalog.offers[0]
        .custom
        .iter()
        .map(|(k, _)| k.as_str())
        .collect();
    assert_eq!(
        keys,
        [] as [&str; 0],
        "the typed values are not among the custom values twice"
    );
}

#[test]
fn a_minimal_package_and_a_schema_three_file_without_the_keys() {
    let xml = with("3", &[("fs:backends", "data")]);
    let catalog = read(&xml).expect("reads");
    let backends = catalog.offers[0].backends.as_ref().expect("backends");
    assert_eq!(backends.order().collect::<Vec<_>>(), [Backend::Data]);
    assert_eq!(
        (backends.wasm.is_none(), backends.remote.is_none()),
        (true, true)
    );
    let none = with("3", &[("fs:maker", "x")]);
    assert_eq!(read(&none).expect("reads").offers[0].backends, None);
    assert_eq!(
        read(&none).expect("reads").offers[0].custom_value("fs:maker"),
        Some("x")
    );
}

#[test]
fn a_schema_one_or_two_file_with_a_schema_three_value_is_refused_whole() {
    let all = [
        ("fs:backends", "native"),
        ("fs:platforms.native", "linux"),
        ("fs:wasm-digest", SHA),
        ("fs:wasm-contract", "1.0"),
        ("fs:remote-contract", "1.0"),
        ("fs:remote-needs-server", "true"),
    ];
    for schema in ["1", "2"] {
        for (key, value) in all {
            let xml = with(schema, &[(key, value)]);
            assert!(
                matches!(read(&xml), Err(ParseError::Schema3InOlderFile { .. })),
                "schema {schema} {key}"
            );
        }
        // control twin: the same file without the value reads
        assert!(
            read(&with(schema, &[("fs:maker", "x")])).is_ok(),
            "schema {schema}"
        );
    }
    // and the place names the offer
    let Err(ParseError::Schema3InOlderFile { place }) =
        read(&with("2", &[("fs:backends", "data")]))
    else {
        panic!("refused");
    };
    assert_eq!(
        (place.component, place.id.as_deref(), place.field),
        (Some(0), Some("a"), Field::Backends)
    );
}

#[test]
fn an_unknown_backend_word_leaves_the_package_out_whole() {
    for bad in ["gopher", "Native", "native, gopher", "native native"] {
        let xml = with("3", &[("fs:backends", bad)]);
        assert_eq!(
            left_out(&xml),
            [(Field::Backends, LeftOutReason::UnknownBackend)],
            "{bad:?}"
        );
        assert_eq!(ids(&xml), ["b"], "{bad:?}: only the other package stays");
    }
    let xml = changed("fs:platforms.gopher", Some("linux"));
    assert_eq!(
        left_out(&xml),
        [(Field::Backends, LeftOutReason::UnknownBackend)]
    );
    assert_eq!(ids(&xml), ["b"]);
    // control twins
    assert_eq!(ids(&with("3", &[("fs:backends", "native")])), ["a", "b"]);
    assert_eq!(ids(&pairs(&full())), ["a", "b"]);
}

#[test]
fn the_digest_of_a_wasm_part_is_typed_and_only_read() {
    let catalog = read(&pairs(&full())).expect("reads");
    let wasm = catalog.offers[0]
        .backends
        .as_ref()
        .and_then(|b| b.wasm.as_ref())
        .expect("wasm");
    assert_eq!(wasm.digest.to_hex(), SHA.repeat(32));
}

#[test]
fn a_derived_flag_written_by_a_publisher_leaves_the_package_out() {
    for key in [
        "fs:needs-native",
        "fs:platform-ready",
        "fs:ios-ready",
        "fs:platform-ready.ios",
    ] {
        let xml = with("3", &[("fs:backends", "data"), (key, "true")]);
        assert_eq!(
            left_out(&xml),
            [(Field::Backends, LeftOutReason::DerivedFlagWritten)],
            "{key}"
        );
        assert_eq!(ids(&xml), ["b"], "{key}");
        // also without any backend value
        let alone = with("3", &[(key, "true")]);
        assert_eq!(ids(&alone), ["b"], "{key} alone");
    }
    // control twins: below schema 3 they are ordinary custom values as before, and a similar key is no derived flag
    let old = read(&with("2", &[("fs:ios-ready", "true")])).expect("reads");
    assert_eq!(old.offers[0].custom_value("fs:ios-ready"), Some("true"));
    assert_eq!(
        ids(&with("3", &[("fs:platform-readyish", "x")])),
        ["a", "b"]
    );
}

#[test]
fn a_left_out_package_still_counts_for_the_doubled_id_check() {
    let bad = with("3", &[("fs:backends", "gopher")]);
    let doubled = bad.replace("<id>b</id>", "<id>a</id>");
    assert!(matches!(
        read(&doubled),
        Err(ParseError::DoubledId { first: 0, .. })
    ));
    assert_eq!(ids(&bad), ["b"], "control: without the doubled id it reads");
}
