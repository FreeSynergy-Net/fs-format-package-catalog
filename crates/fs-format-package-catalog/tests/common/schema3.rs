//! Helpers of the rows on schema 3: a catalog of the given schema whose first offer has the given custom values.
#![allow(dead_code)]

use std::fmt::Write;

use super::{catalog, component};

pub const SHA: &str = "cd";
/// A digest of 64 lower-case hex digits.
pub const DIGEST: &str = "cdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcdcd";

/// A catalog of `schema` with one offer `a` whose `<custom>` holds `values` (key, value) and a second plain offer `b`.
pub fn with(schema: &str, values: &[(&str, &str)]) -> String {
    with_releases(schema, values, "")
}

/// One `<release>` of `version` (`kind` = the `type` attribute, e.g. `stable` or `development`) with one artifact per
/// `(platform, arch)` pair.
pub fn release(version: &str, kind: &str, artifacts: &[(&str, &str)]) -> String {
    let mut out = format!("<release version=\"{version}\" type=\"{kind}\"><artifacts>");
    for (platform, arch) in artifacts {
        let _ = write!(
            out,
            "<artifact type=\"binary\" platform=\"{platform}\" arch=\"{arch}\"><location>https://x/{version}-{platform}-{arch}.tar.gz</location><checksum type=\"sha256\">{DIGEST}</checksum><size type=\"download\">10</size></artifact>"
        );
    }
    out.push_str("</artifacts></release>");
    out
}

/// `with`, plus the `<releases>` element `releases` holds (the `<release>` elements, in file order; empty = none).
pub fn with_releases(schema: &str, values: &[(&str, &str)], releases: &str) -> String {
    let mut custom = String::new();
    for (k, v) in values {
        let _ = write!(custom, "<value key=\"{k}\">{v}</value>");
    }
    let attributes = if schema == "1" {
        "fs-serial=\"7\"".to_owned()
    } else {
        format!("fs-serial=\"7\" fs-schema=\"{schema}\" fs-issued=\"1\" fs-expires=\"2\"")
    };
    let body = format!(
        "{}{}",
        component(
            "a",
            &format!(
                "{}<custom>{custom}</custom>",
                if releases.is_empty() {
                    String::new()
                } else {
                    format!("<releases>{releases}</releases>")
                }
            )
        ),
        component("b", "")
    );
    catalog(&attributes, &body)
}

/// The values of a complete package: all four backends, platforms, wasm and remote parts.
pub fn full() -> Vec<(&'static str, String)> {
    vec![
        ("fs:backends", "wasm, native, remote, data".to_owned()),
        ("fs:platforms.native", "linux, windows".to_owned()),
        ("fs:platforms.wasm", "ios, linux".to_owned()),
        ("fs:wasm-digest", SHA.repeat(32)),
        ("fs:wasm-contract", "1.2".to_owned()),
        ("fs:remote-contract", "1.0".to_owned()),
        ("fs:remote-needs-server", "true".to_owned()),
    ]
}

/// `full()` as the pairs `with` takes.
pub fn pairs(values: &[(&'static str, String)]) -> String {
    let refs: Vec<(&str, &str)> = values.iter().map(|(k, v)| (*k, v.as_str())).collect();
    with("3", &refs)
}

/// `full()` with the value of `key` replaced, added or (`None`) removed.
pub fn changed(key: &'static str, value: Option<&str>) -> String {
    let mut values = full();
    values.retain(|(k, _)| *k != key);
    values.extend(value.map(|v| (key, v.to_owned())));
    pairs(&values)
}
