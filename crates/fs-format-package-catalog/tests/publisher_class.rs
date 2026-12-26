//! Rows on `PublisherClass`: it comes from the class of the signing key that verified the catalog, so the crate has no default
//! class and no function that hands one out. The type has no `Default` (also held by the compile-fail doc test on the type); these
//! rows read the source of this crate and refuse the shapes that would give a class without a verified key.

use std::fs;
use std::path::Path;

fn sources() -> Vec<(String, String)> {
    let mut out = Vec::new();
    collect(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut out);
    out
}

/// Every `.rs` file under `dir`, module directories included.
fn collect(dir: &Path, out: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(dir).expect("src") {
        let path = entry.expect("entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push((
                path.display().to_string(),
                fs::read_to_string(&path).expect("reads"),
            ));
        }
    }
}

#[test]
fn no_default_for_the_publisher_class() {
    let files = sources();
    assert!(
        files
            .iter()
            .any(|(_, text)| text.contains("pub enum PublisherClass")),
        "control: the row sees the type"
    );
    for (name, text) in &files {
        assert!(
            !text.contains("Default for PublisherClass"),
            "{name} implements Default for PublisherClass"
        );
        let at = text.find("pub enum PublisherClass");
        if let Some(at) = at {
            let before = &text[..at];
            let derive = before.rfind("#[derive").map(|from| &before[from..]);
            assert!(
                derive.is_some_and(|d| !d.contains("Default")),
                "the derive of PublisherClass names Default"
            );
        }
    }
}

#[test]
fn no_function_of_the_crate_returns_a_class() {
    for (name, text) in sources() {
        for (number, line) in text.lines().enumerate() {
            let returns =
                line.contains("-> PublisherClass") || line.contains("-> Option<PublisherClass");
            assert!(
                !returns,
                "{name}:{} hands out a class: the consumer takes it from the verified key",
                number + 1
            );
        }
    }
}

#[test]
fn the_class_is_an_argument_never_a_result() {
    // control of the two rows above: the functions that use a class take it as an argument.
    let ready = sources()
        .into_iter()
        .find(|(name, _)| name.ends_with("ready.rs"))
        .expect("ready.rs")
        .1;
    assert!(ready.contains("class: PublisherClass"));
}
