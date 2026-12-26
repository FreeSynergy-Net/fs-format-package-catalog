//! Helpers of the component registry rows: a registry text written from parts.
#![allow(dead_code)]

use fs_format_package_catalog::{ComponentId, ComponentRegistry, Renderer};

/// The four renderers of the test registries (the data file names them; these are test data).
pub const RENDERERS: &str = "[\"blinc\", \"bevy\", \"html\", \"terminal\"]";

/// One `[[components]]` row: id, renderers (comma list of words), optional fallback.
pub fn row(id: &str, renderers: &str, fallback: Option<&str>) -> String {
    let words: Vec<String> = renderers
        .split(',')
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\""))
        .collect();
    let fallback = fallback.map_or(String::new(), |f| format!("fallback = \"{f}\"\n"));
    format!(
        "[[components]]\nid = \"{id}\"\ncontract_version = \"0.1.0\"\nrenderers = [{}]\n{fallback}\n",
        words.join(", ")
    )
}

/// A whole registry text with the bound and the rows.
pub fn text(bound: usize, rows: &[String]) -> String {
    format!(
        "renderers = {RENDERERS}\n[bounds]\nmax_fallback_chain = {bound}\n\n{}",
        rows.concat()
    )
}

/// The registry of the text (must read).
pub fn registry(text: &str) -> ComponentRegistry {
    ComponentRegistry::from_toml(text).expect("the test registry reads")
}

/// An id (must be a kebab word).
pub fn id(word: &str) -> ComponentId {
    ComponentId::new(word).expect("a kebab word")
}

/// A renderer word (must be a kebab word).
pub fn renderer(word: &str) -> Renderer {
    Renderer::new(word).expect("a kebab word")
}

/// The book chain of the cut: a 3D book, a 2D page reader, plain text.
pub fn book_rows() -> Vec<String> {
    vec![
        row("book-3d", "blinc,bevy", Some("page-reader")),
        row("page-reader", "blinc,html", Some("plain-text")),
        row("plain-text", "terminal", None),
    ]
}

/// One `[[components]]` row with a `requires` list (comma list of ids).
pub fn row_requiring(id: &str, renderers: &str, requires: &str) -> String {
    let parents: Vec<String> = requires
        .split(',')
        .filter(|w| !w.is_empty())
        .map(|w| format!("\"{w}\""))
        .collect();
    row(id, renderers, None).replacen(
        "renderers",
        &format!("requires = [{}]\nrenderers", parents.join(", ")),
        1,
    )
}
