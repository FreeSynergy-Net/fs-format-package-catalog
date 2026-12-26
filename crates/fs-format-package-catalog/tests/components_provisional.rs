//! Rows on provisional entries: never offered, skipped to the fallback, not refused by the check, named for the release check.

mod common;

use common::components::{id, registry, renderer, row, text};
use fs_format_package_catalog::{check_registry, fallback_chain};

fn provisional(name: &str, renderers: &str, fallback: Option<&str>) -> String {
    row(name, renderers, fallback).replacen(
        "contract_version",
        "provisional = true\ncontract_version",
        1,
    )
}

fn all(_: &fs_format_package_catalog::ComponentId) -> bool {
    true
}

#[test]
fn a_provisional_component_is_skipped_to_a_non_provisional_fallback() {
    let rows = vec![
        provisional("book-3d", "blinc,html", Some("page-reader")),
        row("page-reader", "blinc,html", None),
    ];
    let reg = registry(&text(3, &rows));
    let chosen = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &all).expect("fallback");
    assert_eq!(chosen.component, id("page-reader"));
    assert_eq!(chosen.path, vec![id("book-3d"), id("page-reader")]);
    let control = vec![
        row("book-3d", "blinc,html", Some("page-reader")),
        row("page-reader", "blinc,html", None),
    ];
    let reg = registry(&text(3, &control));
    let chosen = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &all).expect("itself");
    assert_eq!(
        chosen.component,
        id("book-3d"),
        "not provisional: unchanged"
    );
}

#[test]
fn a_provisional_only_chain_is_not_available_with_its_own_code() {
    let reg = registry(&text(3, &[provisional("book-3d", "blinc", None)]));
    let refused = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &all).unwrap_err();
    assert_eq!(refused.code(), "component-provisional");
    assert_eq!(refused.path, vec![id("book-3d")]);
    let other = fallback_chain(&reg, &id("book-3d"), &renderer("html"), &all).unwrap_err();
    assert_eq!(
        other.code(),
        "component-not-available",
        "it does not run on html anyway: the plain reason"
    );
}

#[test]
fn the_check_keeps_provisional_entries_and_names_them() {
    let rows = vec![
        provisional("a", "blinc", None),
        row("b", "blinc", None),
        provisional("c", "html", Some("b")),
    ];
    let reg = registry(&text(3, &rows));
    assert!(
        check_registry(&reg).is_empty(),
        "data under construction is no finding"
    );
    assert_eq!(reg.provisional_ids(), vec![&id("a"), &id("c")]);
    let clean = registry(&text(3, &[row("b", "blinc", None)]));
    assert_eq!(
        clean.provisional_ids(),
        Vec::<&fs_format_package_catalog::ComponentId>::new()
    );
}
