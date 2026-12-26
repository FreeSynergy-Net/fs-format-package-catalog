//! Rows on the choice of a component per renderer: directly, by fallback, ending in not available, and the walk's guards.

mod common;

use common::components::{book_rows, id, registry, renderer, row, text};
use fs_format_package_catalog::{NotAvailableReason, fallback_chain};

fn all(_: &fs_format_package_catalog::ComponentId) -> bool {
    true
}

#[test]
fn chosen_directly_when_it_runs_on_the_renderer() {
    let reg = registry(&text(3, &book_rows()));
    let chosen = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &all).expect("fits");
    assert_eq!(chosen.component, id("book-3d"));
    assert_eq!(chosen.path, vec![id("book-3d")]);
}

#[test]
fn chosen_by_fallback_names_the_path() {
    let reg = registry(&text(3, &book_rows()));
    let html = fallback_chain(&reg, &id("book-3d"), &renderer("html"), &all).expect("page reader");
    assert_eq!(html.component, id("page-reader"));
    assert_eq!(html.path, vec![id("book-3d"), id("page-reader")]);
    let term = fallback_chain(&reg, &id("book-3d"), &renderer("terminal"), &all).expect("text");
    assert_eq!(term.component, id("plain-text"));
    assert_eq!(term.path.len(), 3);
}

#[test]
fn a_chain_may_end_in_not_available_and_names_why() {
    let rows = vec![
        row("book-3d", "blinc,bevy", Some("page-reader")),
        row("page-reader", "blinc,html", None),
    ];
    let reg = registry(&text(3, &rows));
    let control = fallback_chain(&reg, &id("book-3d"), &renderer("html"), &all);
    assert!(control.is_ok(), "control: the page reader fits html");
    let refused = fallback_chain(&reg, &id("book-3d"), &renderer("terminal"), &all).unwrap_err();
    assert_eq!(refused.first, id("book-3d"));
    assert_eq!(refused.renderer, renderer("terminal"));
    assert_eq!(refused.code(), "component-not-available");
    assert_eq!(refused.path.len(), 2);
}

#[test]
fn a_renderer_outside_the_list_is_not_available() {
    let reg = registry(&text(3, &book_rows()));
    let refused = fallback_chain(&reg, &id("book-3d"), &renderer("gopher"), &all).unwrap_err();
    assert_eq!(refused.reason, NotAvailableReason::RendererUnknown);
    assert_eq!(refused.code(), "renderer-unknown");
}

#[test]
fn an_unknown_component_is_not_available() {
    let reg = registry(&text(3, &book_rows()));
    let refused = fallback_chain(&reg, &id("ghost"), &renderer("blinc"), &all).unwrap_err();
    assert_eq!(refused.code(), "component-unknown");
}

#[test]
fn a_missing_fallback_at_run_time_is_not_available_never_skipped() {
    let reg = registry(&text(3, &[row("a", "blinc", Some("ghost"))]));
    let control = fallback_chain(&reg, &id("a"), &renderer("blinc"), &all);
    assert!(control.is_ok(), "control: the component itself fits");
    let refused = fallback_chain(&reg, &id("a"), &renderer("html"), &all).unwrap_err();
    assert_eq!(refused.code(), "fallback-missing");
}

#[test]
fn a_cycle_ends_in_not_available_without_overflow() {
    let rows = vec![row("a", "blinc", Some("b")), row("b", "blinc", Some("a"))];
    let reg = registry(&text(8, &rows));
    let control = fallback_chain(&reg, &id("a"), &renderer("blinc"), &all);
    assert!(
        control.is_ok(),
        "control: a fitting component never needs the walk"
    );
    let refused = fallback_chain(&reg, &id("a"), &renderer("html"), &all).unwrap_err();
    assert_eq!(refused.code(), "fallback-cycle");
    let selfie = registry(&text(8, &[row("s", "blinc", Some("s"))]));
    let refused = fallback_chain(&selfie, &id("s"), &renderer("html"), &all).unwrap_err();
    assert_eq!(refused.code(), "fallback-cycle");
}

#[test]
fn the_walk_stops_at_the_bound_and_one_more_step_is_refused() {
    let rows = vec![
        row("a", "blinc", Some("b")),
        row("b", "blinc", Some("c")),
        row("c", "blinc", Some("d")),
        row("d", "terminal", None),
    ];
    let at = registry(&text(3, &rows));
    let control = fallback_chain(&at, &id("a"), &renderer("terminal"), &all);
    assert_eq!(
        control.expect("three steps at bound three").component,
        id("d")
    );
    let under = registry(&text(2, &rows));
    let refused = fallback_chain(&under, &id("a"), &renderer("terminal"), &all).unwrap_err();
    assert_eq!(refused.code(), "chain-too-long");
}

#[test]
fn a_component_that_fits_but_is_not_offered_is_skipped_to_its_fallback() {
    let reg = registry(&text(3, &book_rows()));
    let only_page = |c: &fs_format_package_catalog::ComponentId| c.as_str() == "page-reader";
    let chosen =
        fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &only_page).expect("page");
    assert_eq!(chosen.component, id("page-reader"));
    let control = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &all).expect("offered");
    assert_eq!(control.component, id("book-3d"));
    let none = |_: &fs_format_package_catalog::ComponentId| false;
    let refused = fallback_chain(&reg, &id("book-3d"), &renderer("blinc"), &none).unwrap_err();
    assert_eq!(refused.code(), "component-not-available");
}

#[test]
fn a_fallback_can_never_widen_what_is_offered() {
    let reg = registry(&text(3, &book_rows()));
    let not_text = |c: &fs_format_package_catalog::ComponentId| c.as_str() != "plain-text";
    let refused =
        fallback_chain(&reg, &id("book-3d"), &renderer("terminal"), &not_text).unwrap_err();
    assert_eq!(refused.code(), "component-not-available");
    let control = fallback_chain(&reg, &id("book-3d"), &renderer("terminal"), &all);
    assert!(control.is_ok(), "control: offered, it is picked");
}
