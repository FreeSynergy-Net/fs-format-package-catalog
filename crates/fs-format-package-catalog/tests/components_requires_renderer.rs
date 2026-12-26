//! Rows on the renderer of the ancestors: a child is offered on a renderer only when every parent, and every parent of those,
//! also runs on that renderer. Each refusal has a control twin where the ancestor runs there too.

mod common;

use common::components::{id, registry, renderer, row, row_requiring, text};
use fs_format_package_catalog::{ComponentId, fallback_chain};

fn all(_: &ComponentId) -> bool {
    true
}

fn with_fallback(written: &str, fallback: &str) -> String {
    written.replacen(
        "renderers",
        &format!("fallback = \"{fallback}\"\nrenderers"),
        1,
    )
}

#[test]
fn a_parent_that_cannot_draw_on_the_renderer_sends_the_child_to_its_fallback() {
    let rows = vec![
        row("lists", "bevy", None),
        with_fallback(&row_requiring("kanban", "blinc", "lists"), "plain"),
        row("plain", "blinc", None),
    ];
    let reg = registry(&text(3, &rows));
    let chosen = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).expect("fallback");
    assert_eq!(chosen.component, id("plain"));
    assert_eq!(chosen.path, vec![id("kanban"), id("plain")]);
}

#[test]
fn a_parent_that_cannot_draw_and_no_fallback_is_parent_not_offered() {
    let rows = vec![
        row("lists", "bevy", None),
        row_requiring("kanban", "blinc", "lists"),
    ];
    let reg = registry(&text(3, &rows));
    let refused = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).unwrap_err();
    assert_eq!(refused.code(), "parent-not-offered");
    assert_eq!(refused.path, vec![id("kanban")]);
}

#[test]
fn twin_a_parent_that_runs_on_the_renderer_too_is_chosen() {
    let rows = vec![
        row("lists", "blinc,bevy", None),
        with_fallback(&row_requiring("kanban", "blinc", "lists"), "plain"),
        row("plain", "blinc", None),
    ];
    let reg = registry(&text(3, &rows));
    let chosen = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).expect("chosen");
    assert_eq!(chosen.component, id("kanban"));
    let on_bevy = fallback_chain(&reg, &id("lists"), &renderer("bevy"), &all).expect("chosen");
    assert_eq!(on_bevy.component, id("lists"));
}

#[test]
fn a_grandparent_that_cannot_draw_blocks_the_leaf() {
    let blocked = vec![
        row("root", "bevy", None),
        row_requiring("mid", "blinc", "root"),
        with_fallback(&row_requiring("leaf", "blinc", "mid"), "plain"),
        row("plain", "blinc", None),
    ];
    let reg = registry(&text(3, &blocked));
    let chosen = fallback_chain(&reg, &id("leaf"), &renderer("blinc"), &all).expect("fallback");
    assert_eq!(chosen.component, id("plain"));
    let open = vec![
        row("root", "blinc", None),
        row_requiring("mid", "blinc", "root"),
        with_fallback(&row_requiring("leaf", "blinc", "mid"), "plain"),
        row("plain", "blinc", None),
    ];
    let reg = registry(&text(3, &open));
    let chosen = fallback_chain(&reg, &id("leaf"), &renderer("blinc"), &all).expect("chosen");
    assert_eq!(chosen.component, id("leaf"));
}
