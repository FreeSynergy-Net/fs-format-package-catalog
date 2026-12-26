//! Rows on the schema 3 values that do not read: a package is left out whole with a reason, each with a control twin; the derived flags.

mod common;

use common::read;
use common::schema3::{SHA, changed, full, pairs, with};
use fs_format_package_catalog::{Field, LeftOutReason, MAX_PLATFORM_NAMES};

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

fn each_is_left_out(refusals: &[(&str, String)]) {
    for (what, xml) in refusals {
        assert_eq!(
            left_out(xml),
            [(Field::Backends, LeftOutReason::BackendsRefused)],
            "{what}"
        );
        assert_eq!(ids(xml), ["b"], "{what}");
    }
}

#[test]
fn a_package_whose_backend_values_do_not_read_is_left_out_each_with_a_control() {
    let sha = SHA.repeat(32);
    let refusals: Vec<(&str, String)> = vec![
        ("an empty list", changed("fs:backends", Some(""))),
        (
            "a doubled word",
            changed("fs:backends", Some("wasm, native, wasm, remote, data")),
        ),
        (
            "platforms of a backend that is not declared",
            changed("fs:backends", Some("wasm, remote, data")),
        ),
        (
            "a platform name that is no word",
            changed("fs:platforms.native", Some("linux, ../etc")),
        ),
        (
            "a doubled platform name",
            changed("fs:platforms.native", Some("linux, linux")),
        ),
        (
            "an empty platform list",
            changed("fs:platforms.native", Some("")),
        ),
        (
            "too many platform names",
            changed(
                "fs:platforms.native",
                Some(
                    &(0..=MAX_PLATFORM_NAMES)
                        .map(|n| format!("p{n}"))
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
            ),
        ),
        (
            "a wasm part without its digest",
            changed("fs:wasm-digest", None),
        ),
        (
            "a wasm part without its contract",
            changed("fs:wasm-contract", None),
        ),
        (
            "an upper-case digest",
            changed("fs:wasm-digest", Some(&sha.to_uppercase())),
        ),
        (
            "a short digest",
            changed("fs:wasm-digest", Some(&sha[..63])),
        ),
    ];
    each_is_left_out(&refusals);
    assert_eq!(
        left_out(&pairs(&full())),
        [],
        "control: the good values read"
    );
}

#[test]
fn a_contract_or_a_flag_that_does_not_read_leaves_the_package_out() {
    let refusals: Vec<(&str, String)> = vec![
        (
            "a contract of one number",
            changed("fs:wasm-contract", Some("1")),
        ),
        (
            "a contract with a sign",
            changed("fs:wasm-contract", Some("+1.0")),
        ),
        (
            "a contract of three numbers",
            changed("fs:wasm-contract", Some("1.0.0")),
        ),
        (
            "a contract that is no number",
            changed("fs:remote-contract", Some("1.x")),
        ),
        (
            "a contract number too long",
            changed("fs:remote-contract", Some("1.1234567890")),
        ),
        (
            "a remote part without needs-server",
            changed("fs:remote-needs-server", None),
        ),
        (
            "a needs-server that is no boolean",
            changed("fs:remote-needs-server", Some("yes")),
        ),
        (
            "a needs-server in capitals",
            changed("fs:remote-needs-server", Some("True")),
        ),
        (
            "a remote part without its contract",
            changed("fs:remote-contract", None),
        ),
    ];
    each_is_left_out(&refusals);
    // control twins: the good values, the longest list and the longest contract numbers read
    assert_eq!(left_out(&pairs(&full())), []);
    let longest = (0..MAX_PLATFORM_NAMES)
        .map(|n| format!("p{n}"))
        .collect::<Vec<_>>()
        .join(", ");
    assert_eq!(
        left_out(&changed("fs:platforms.native", Some(&longest))),
        []
    );
    assert_eq!(
        left_out(&changed("fs:remote-contract", Some("123456789.123456789"))),
        []
    );
}

#[test]
fn parts_without_their_backend_and_keys_without_the_list_leave_the_package_out() {
    let no_wasm = changed("fs:backends", Some("native, remote, data"));
    assert_eq!(
        left_out(&no_wasm),
        [(Field::Backends, LeftOutReason::BackendsRefused)],
        "wasm part but no wasm"
    );
    let no_remote = changed("fs:backends", Some("native, wasm, data"));
    assert_eq!(
        left_out(&no_remote),
        [(Field::Backends, LeftOutReason::BackendsRefused)],
        "remote part but no remote"
    );
    let no_list = changed("fs:backends", None);
    assert_eq!(
        left_out(&no_list),
        [(Field::Backends, LeftOutReason::BackendsRefused)],
        "parts without the list"
    );
}

#[test]
fn a_repeated_backend_key_leaves_the_package_out_it_never_takes_the_first() {
    let xml = with("3", &[("fs:backends", "data"), ("fs:backends", "native")]);
    assert_eq!(
        left_out(&xml),
        [(Field::Backends, LeftOutReason::BackendsRefused)]
    );
    assert_eq!(ids(&xml), ["b"]);
}
