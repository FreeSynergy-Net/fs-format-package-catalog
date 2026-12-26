//! Rows on a registry built from parts with a doubled id: the check reports it, the walk uses the FIRST entry, every run alike.

mod common;

use common::components::{id, registry, renderer, text};
use fs_format_package_catalog::{
    ChainBound, ComponentEntry, ComponentRegistry, ComponentVersion, RegistryFinding,
    check_registry, fallback_chain,
};

fn entry(name: &str, renderers: &[&str], fallback: Option<&str>) -> ComponentEntry {
    let version = ComponentVersion::parse("0.1.0").expect("version");
    let words = renderers.iter().map(|w| renderer(w)).collect();
    ComponentEntry::new(id(name), version, words, fallback.map(id))
}

fn built(entries: Vec<ComponentEntry>) -> ComponentRegistry {
    let names = registry(&text(3, &[]));
    let bound = ChainBound::new(3).expect("bound");
    ComponentRegistry::from_parts(names.renderers().to_vec(), bound, entries).expect("parts")
}

fn codes(reg: &ComponentRegistry) -> Vec<&'static str> {
    check_registry(reg)
        .iter()
        .map(RegistryFinding::code)
        .collect()
}

#[test]
fn a_doubled_id_never_passes_the_check_and_unique_ids_do() {
    let twice = built(vec![
        entry("a", &["blinc"], None),
        entry("b", &["html"], None),
        entry("a", &["html"], None),
    ]);
    assert_eq!(codes(&twice), vec!["duplicate-id"]);
    let thrice = built(vec![
        entry("a", &["blinc"], None),
        entry("a", &["html"], None),
        entry("a", &["bevy"], None),
    ]);
    assert_eq!(codes(&thrice), vec!["duplicate-id"], "reported once per id");
    let unique = built(vec![
        entry("a", &["blinc"], None),
        entry("b", &["html"], None),
    ]);
    assert_eq!(codes(&unique), Vec::<&str>::new());
}

#[test]
fn the_walk_over_a_doubled_id_ends_and_uses_the_first_entry() {
    let reg = built(vec![
        entry("a", &["blinc"], Some("b")),
        entry("b", &["html"], None),
        entry("a", &["terminal"], Some("a")),
    ]);
    let always = |_: &_| true;
    for _ in 0..3 {
        let first = fallback_chain(&reg, &id("a"), &renderer("blinc"), &always).expect("first");
        assert_eq!(first.path, vec![id("a")]);
        let html = fallback_chain(&reg, &id("a"), &renderer("html"), &always).expect("via b");
        assert_eq!(
            html.path,
            vec![id("a"), id("b")],
            "the first a falls back to b"
        );
        let second = fallback_chain(&reg, &id("a"), &renderer("terminal"), &always);
        assert_eq!(
            second.unwrap_err().code(),
            "component-not-available",
            "the second a (terminal, loops to itself) is never read"
        );
    }
    assert_eq!(
        reg.get(&id("a")).expect("a").renderers,
        vec![renderer("blinc")]
    );
}
