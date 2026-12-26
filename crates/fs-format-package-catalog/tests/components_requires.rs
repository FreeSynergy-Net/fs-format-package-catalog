//! Rows on `requires` (child requires parent): the reader bound, the check refusals and the run-time offer, each with a control twin.

mod common;

use common::components::{id, registry, renderer, row, row_requiring, text};
use fs_format_package_catalog::{
    ComponentId, ComponentRegistry, MAX_REQUIRES, RegistryError, check_registry, fallback_chain,
};

fn codes(text: &str) -> Vec<&'static str> {
    check_registry(&registry(text))
        .iter()
        .map(fs_format_package_catalog::RegistryFinding::code)
        .collect()
}

fn all(_: &ComponentId) -> bool {
    true
}

#[test]
fn a_child_with_a_present_parent_reads_checks_and_is_chosen() {
    let rows = vec![
        row("lists", "blinc", None),
        row_requiring("kanban", "blinc", "lists"),
    ];
    let reg = registry(&text(3, &rows));
    assert_eq!(
        reg.get(&id("kanban")).expect("entry").requires(),
        [id("lists")]
    );
    assert_eq!(reg.get(&id("lists")).expect("entry").requires(), []);
    assert_eq!(check_registry(&reg), Vec::new());
    let chosen = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).expect("chosen");
    assert_eq!(chosen.component, id("kanban"));
}

#[test]
fn a_missing_parent_is_refused() {
    let found = codes(&text(3, &[row_requiring("kanban", "blinc", "ghost")]));
    assert_eq!(found, vec!["requires-missing"]);
    let control = vec![
        row("ghost", "blinc", None),
        row_requiring("kanban", "blinc", "ghost"),
    ];
    assert_eq!(codes(&text(3, &control)), Vec::<&str>::new());
}

#[test]
fn a_cycle_and_a_self_cycle_are_refused() {
    let ring = vec![
        row_requiring("a", "blinc", "b"),
        row_requiring("b", "blinc", "a"),
    ];
    let found = codes(&text(3, &ring));
    assert_eq!(found, vec!["requires-cycle", "requires-cycle"]);
    let own = codes(&text(3, &[row_requiring("a", "blinc", "a")]));
    assert_eq!(own, vec!["requires-cycle"]);
    let three = vec![
        row_requiring("a", "blinc", "b"),
        row_requiring("b", "blinc", "c"),
        row_requiring("c", "blinc", "b"),
    ];
    let found = check_registry(&registry(&text(3, &three)));
    assert_eq!(found.len(), 2, "b and c cycle, a only hangs on the ring");
    let control = vec![row_requiring("a", "blinc", "b"), row("b", "blinc", None)];
    assert_eq!(codes(&text(3, &control)), Vec::<&str>::new());
}

#[test]
fn a_cyclic_parent_chain_does_not_loop_the_choice() {
    let ring = vec![
        row_requiring("a", "blinc", "b"),
        row_requiring("b", "blinc", "a"),
    ];
    let reg = registry(&text(3, &ring));
    let chosen = fallback_chain(&reg, &id("a"), &renderer("blinc"), &all);
    assert_eq!(chosen.expect("both offered").component, id("a"));
}

#[test]
fn a_child_whose_parent_is_not_offered_is_not_offered() {
    let rows = vec![
        row("lists", "blinc", None),
        row_requiring("kanban", "blinc", "lists"),
    ];
    let reg = registry(&text(3, &rows));
    let no_lists = |c: &ComponentId| c != &id("lists");
    let refused = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &no_lists).unwrap_err();
    assert_eq!(refused.code(), "parent-not-offered");
    assert_eq!(refused.path, vec![id("kanban")]);
    assert!(fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).is_ok());
}

#[test]
fn a_provisional_or_grandparent_blocks_and_the_fallback_is_used() {
    let provisional = row("lists", "blinc", None).replacen(
        "contract_version",
        "provisional = true\ncontract_version",
        1,
    );
    let kanban = row_requiring("kanban", "blinc", "lists").replacen(
        "renderers",
        "fallback = \"plain\"\nrenderers",
        1,
    );
    let rows = vec![provisional, kanban, row("plain", "blinc", None)];
    let reg = registry(&text(3, &rows));
    let chosen = fallback_chain(&reg, &id("kanban"), &renderer("blinc"), &all).expect("fallback");
    assert_eq!(chosen.component, id("plain"));
    let deep = vec![
        row("root", "blinc", None),
        row_requiring("mid", "blinc", "root"),
        row_requiring("leaf", "blinc", "mid"),
    ];
    let reg = registry(&text(3, &deep));
    let no_root = |c: &ComponentId| c != &id("root");
    let refused = fallback_chain(&reg, &id("leaf"), &renderer("blinc"), &no_root).unwrap_err();
    assert_eq!(refused.code(), "parent-not-offered");
}

#[test]
fn the_requires_list_is_bounded_and_every_id_is_validated() {
    let many = |count: usize| {
        let parents: Vec<String> = (0..count).map(|n| format!("p{n}")).collect();
        text(3, &[row_requiring("a", "blinc", &parents.join(","))])
    };
    assert!(ComponentRegistry::from_toml(&many(MAX_REQUIRES)).is_ok());
    assert_eq!(
        ComponentRegistry::from_toml(&many(MAX_REQUIRES + 1)).unwrap_err(),
        RegistryError::TooMany { what: "requires" }
    );
    let bad_id = text(3, &[row_requiring("a", "blinc", "Not Kebab")]);
    assert_eq!(
        ComponentRegistry::from_toml(&bad_id).unwrap_err(),
        RegistryError::BadValue { key: "requires" }
    );
    let doubled = text(3, &[row_requiring("a", "blinc", "b,b")]);
    assert_eq!(
        ComponentRegistry::from_toml(&doubled).unwrap_err(),
        RegistryError::BadValue { key: "requires" }
    );
    let wrong_type = text(3, &[row("a", "blinc", None)]).replacen(
        "contract_version",
        "requires = \"b\"\ncontract_version",
        1,
    );
    assert_eq!(
        ComponentRegistry::from_toml(&wrong_type).unwrap_err(),
        RegistryError::BadValue { key: "requires" }
    );
}
