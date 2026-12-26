//! Rows on the catalog check of a registry: each refusal has a control twin; a chain ending in not available is no finding.

mod common;

use common::components::{book_rows, id, registry, renderer, row, text};
use fs_format_package_catalog::{
    ChainBound, ComponentEntry, ComponentRegistry, ComponentVersion, RegistryFinding,
    check_registry,
};

fn codes(text: &str) -> Vec<&'static str> {
    check_registry(&registry(text))
        .iter()
        .map(RegistryFinding::code)
        .collect()
}

#[test]
fn a_clean_registry_has_no_finding_and_a_chain_may_end_in_not_available() {
    assert_eq!(codes(&text(3, &book_rows())), Vec::<&str>::new());
    let ends = vec![
        row("book-3d", "blinc,bevy", Some("page-reader")),
        row("page-reader", "blinc,html", None),
    ];
    assert!(
        codes(&text(3, &ends)).is_empty(),
        "no component fits the terminal: not a finding"
    );
}

#[test]
fn a_cycle_is_refused() {
    let rows = vec![row("a", "blinc", Some("b")), row("b", "blinc", Some("a"))];
    let found = codes(&text(8, &rows));
    assert!(found.contains(&"fallback-cycle"));
    let control = vec![row("a", "blinc", Some("b")), row("b", "blinc", None)];
    assert_eq!(codes(&text(8, &control)), Vec::<&str>::new());
}

#[test]
fn a_chain_at_the_bound_is_fine_and_one_more_is_refused() {
    let rows = vec![
        row("a", "blinc", Some("b")),
        row("b", "blinc", Some("c")),
        row("c", "blinc", Some("d")),
        row("d", "blinc", None),
    ];
    assert!(
        codes(&text(3, &rows)).is_empty(),
        "three steps at bound three"
    );
    let found = codes(&text(2, &rows));
    assert_eq!(
        found,
        vec!["chain-too-long"],
        "only a is too long: b and c are within two steps"
    );
}

#[test]
fn a_missing_fallback_is_refused() {
    let found = check_registry(&registry(&text(3, &[row("a", "blinc", Some("ghost"))])));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code(), "fallback-missing");
    assert_eq!(
        codes(&text(3, &[row("a", "blinc", None)])),
        Vec::<&str>::new()
    );
}

#[test]
fn a_duplicate_id_is_refused_in_the_check_and_in_the_reader() {
    let rows = vec![row("a", "blinc", None), row("a", "html", None)];
    let refused = ComponentRegistry::from_toml(&text(3, &rows)).unwrap_err();
    assert_eq!(refused.code(), "registry-duplicate-id");
    let version = ComponentVersion::parse("0.1.0").expect("version");
    let entry = |r: &str| ComponentEntry::new(id("a"), version, vec![renderer(r)], None);
    let reg = registry(&text(3, &[]));
    let built = ComponentRegistry::from_parts(
        reg.renderers().to_vec(),
        ChainBound::new(3).expect("bound"),
        vec![entry("blinc"), entry("html")],
    )
    .expect("parts");
    assert_eq!(check_registry(&built)[0].code(), "duplicate-id");
    let single = ComponentRegistry::from_parts(
        reg.renderers().to_vec(),
        ChainBound::new(3).expect("bound"),
        vec![entry("blinc")],
    )
    .expect("parts");
    assert_eq!(check_registry(&single), Vec::new());
}

#[test]
fn a_renderer_word_outside_the_closed_list_is_refused() {
    let found = check_registry(&registry(&text(3, &[row("a", "blinc,gopher", None)])));
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].code(), "unknown-renderer");
    assert_eq!(
        codes(&text(3, &[row("a", "blinc,terminal", None)])),
        Vec::<&str>::new()
    );
}

#[test]
fn a_hostile_registry_is_checked_without_recursion() {
    let ring = |size: usize| -> Vec<String> {
        (0..size)
            .map(|n| {
                row(
                    &format!("c{n}"),
                    "blinc",
                    Some(&format!("c{}", (n + 1) % size)),
                )
            })
            .collect()
    };
    let small = codes(&text(8, &ring(5)));
    assert!(
        small.contains(&"fallback-cycle"),
        "a ring of five is a cycle"
    );
    let big = codes(&text(8, &ring(200)));
    assert!(
        big.contains(&"chain-too-long"),
        "a ring of 200 passes the bound before it closes: refused, no overflow"
    );
    let chain: Vec<String> = (0..200)
        .map(|n| {
            row(
                &format!("c{n}"),
                "blinc",
                (n < 199).then(|| format!("c{}", n + 1)).as_deref(),
            )
        })
        .collect();
    assert!(codes(&text(8, &chain)).contains(&"chain-too-long"));
}
