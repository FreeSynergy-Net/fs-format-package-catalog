//! Rows on the registry reader: closed keys, bounds, ceilings (data may only lower them), no raw text echoed.

mod common;

use common::components::{RENDERERS, book_rows, row, text};
use fs_format_package_catalog::{
    ComponentRegistry, MAX_COMPONENTS, MAX_FALLBACK_CHAIN, MAX_REGISTRY_BYTES, NotAvailableReason,
    RegistryError,
};

#[test]
fn a_good_registry_reads_with_its_bound_and_renderers() {
    let reg = ComponentRegistry::from_toml(&text(3, &book_rows())).expect("reads");
    assert_eq!(reg.chain_bound().steps(), 3);
    assert_eq!(reg.renderers().len(), 4);
    assert_eq!(reg.entries().len(), 3);
    assert_eq!(reg.entries()[0].contract_version.to_string(), "0.1.0");
}

#[test]
fn every_refusal_of_the_reader_has_a_control_twin() {
    let good = text(3, &[row("a", "blinc", None)]);
    assert!(ComponentRegistry::from_toml(&good).is_ok());
    let row_with = |old: &str, new: &str| good.replace(old, new);
    let cases: Vec<(&str, String, RegistryError)> = vec![
        ("not toml", "id = ".to_owned(), RegistryError::NotToml),
        (
            "unknown top key",
            format!("colour = 1\n{good}"),
            RegistryError::UnknownKey { table: "top" },
        ),
        (
            "unknown entry key",
            format!("{good}extra = 1\n"),
            RegistryError::UnknownKey {
                table: "components",
            },
        ),
        (
            "unknown bounds key",
            row_with("[bounds]", "[bounds]\nother = 1"),
            RegistryError::UnknownKey { table: "bounds" },
        ),
        (
            "missing bounds",
            good.replace("[bounds]\nmax_fallback_chain = 3", ""),
            RegistryError::Missing { key: "bounds" },
        ),
        (
            "bound above ceiling",
            row_with("= 3\n", &format!("= {}\n", MAX_FALLBACK_CHAIN + 1)),
            RegistryError::BoundAboveCeiling,
        ),
        (
            "negative bound",
            row_with("= 3\n", "= -1\n"),
            RegistryError::BadValue {
                key: "max_fallback_chain",
            },
        ),
        (
            "bad id",
            row_with("id = \"a\"", "id = \"A\""),
            RegistryError::BadValue { key: "id" },
        ),
        (
            "bad version",
            row_with("0.1.0", "0.1"),
            RegistryError::BadValue {
                key: "contract_version",
            },
        ),
        (
            "bad fallback word",
            row_with(
                "renderers = [\"blinc\"]",
                "renderers = [\"blinc\"]\nfallback = \"X y\"",
            ),
            RegistryError::BadValue { key: "fallback" },
        ),
        (
            "doubled renderer",
            row_with("[\"blinc\"]", "[\"blinc\", \"blinc\"]"),
            RegistryError::DoubledRenderer,
        ),
        (
            "missing id",
            row_with("id = \"a\"\n", ""),
            RegistryError::Missing { key: "id" },
        ),
    ];
    for (name, text, expected) in cases {
        let refused = ComponentRegistry::from_toml(&text).unwrap_err();
        assert_eq!(refused, expected, "{name}");
    }
}

#[test]
fn the_data_may_lower_the_ceiling_but_not_raise_it() {
    let at = text(MAX_FALLBACK_CHAIN, &[]);
    assert!(
        ComponentRegistry::from_toml(&at).is_ok(),
        "control: the ceiling itself"
    );
    let above = text(MAX_FALLBACK_CHAIN + 1, &[]);
    assert_eq!(
        ComponentRegistry::from_toml(&above).unwrap_err().code(),
        "registry-bound-above-ceiling"
    );
}

#[test]
fn sizes_are_bounded() {
    let big = format!("{}#{}\n", text(3, &[]), "x".repeat(MAX_REGISTRY_BYTES));
    assert_eq!(
        ComponentRegistry::from_toml(&big).unwrap_err(),
        RegistryError::TooBig
    );
    let rows: Vec<String> = (0..=MAX_COMPONENTS)
        .map(|n| row(&format!("c{}", id_word(n)), "blinc", None))
        .collect();
    let many = text(3, &rows);
    assert!(
        many.len() <= MAX_REGISTRY_BYTES,
        "the row count, not the byte size, refuses"
    );
    assert_eq!(
        ComponentRegistry::from_toml(&many).unwrap_err().code(),
        "registry-too-many"
    );
    let control: Vec<String> = (0..MAX_COMPONENTS)
        .map(|n| row(&format!("c{}", id_word(n)), "blinc", None))
        .collect();
    assert!(ComponentRegistry::from_toml(&text(3, &control)).is_ok());
}

fn id_word(n: usize) -> String {
    n.to_string()
}

#[test]
fn an_error_never_echoes_the_text_of_the_file() {
    let secret = "supersecretvalue";
    let bad = text(3, &[row("a", "blinc", None)]).replace("\"a\"", &format!("\"{secret}!\""));
    let refused = ComponentRegistry::from_toml(&bad).unwrap_err();
    assert!(!format!("{refused} {refused:?}").contains(secret));
    let not_toml = format!("{secret} = ");
    let refused = ComponentRegistry::from_toml(&not_toml).unwrap_err();
    assert!(!format!("{refused} {refused:?}").contains(secret));
    let unknown = format!("{secret} = 1\n{RENDERERS}");
    let refused = ComponentRegistry::from_toml(&unknown).unwrap_err();
    assert!(!format!("{refused} {refused:?}").contains(secret));
}

#[test]
fn the_reasons_have_stable_codes() {
    let codes = [
        (
            NotAvailableReason::ComponentNotAvailable,
            "component-not-available",
        ),
        (NotAvailableReason::ComponentUnknown, "component-unknown"),
        (NotAvailableReason::RendererUnknown, "renderer-unknown"),
        (NotAvailableReason::FallbackMissing, "fallback-missing"),
        (NotAvailableReason::FallbackCycle, "fallback-cycle"),
        (NotAvailableReason::ChainTooLong, "chain-too-long"),
    ];
    for (reason, code) in codes {
        assert_eq!(reason.code(), code);
    }
}
