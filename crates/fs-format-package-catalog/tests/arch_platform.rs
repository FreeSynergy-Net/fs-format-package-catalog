//! Rows on the two artifact words of schema 2 and 3 (`arch` and `platform`, no joined string) and on schema 1, which keeps
//! its one free `platform` text. Every refusal has a control twin: the same file with the fault removed passes.

use fs_format_package_catalog::{Field, LeftOutReason, MAX_WORD_BYTES};

mod common;
use common::{catalog, component, read};

/// A catalog of `schema` with one release holding one artifact with the extra attributes `words`.
fn with(schema: &str, words: &str) -> String {
    let sha = "ab".repeat(32);
    let artifact = format!(
        "<artifact type=\"binary\" {words}><location>https://x/a.tar.gz</location><checksum type=\"sha256\">{sha}</checksum><size type=\"download\">10</size></artifact>"
    );
    let release = format!(
        "<releases><release version=\"1\"><artifacts>{artifact}</artifacts></release></releases>"
    );
    let attributes = if schema == "1" {
        "fs-serial=\"7\"".to_owned()
    } else {
        format!("fs-serial=\"7\" fs-schema=\"{schema}\" fs-issued=\"1\" fs-expires=\"2\"")
    };
    catalog(&attributes, &component("a", &release))
}

/// `(arch, platform)`.
type Pair = (Option<String>, Option<String>);

/// `(arch, platform)` of the one artifact, and the reasons left out.
fn words(xml: &str) -> (Option<Pair>, Vec<(Field, LeftOutReason)>) {
    let read = read(xml).expect("the catalog reads");
    let found = read.offers[0].releases[0]
        .artifacts
        .first()
        .map(|a| (a.arch.clone(), a.platform.clone()));
    let reasons = read
        .left_out
        .iter()
        .map(|l| (l.place.field, l.reason))
        .collect();
    (found, reasons)
}

fn pair(arch: &str, platform: &str) -> Pair {
    (Some(arch.to_owned()), Some(platform.to_owned()))
}

#[test]
fn both_words_are_read_as_written_in_schema_two_and_three() {
    for schema in ["2", "3"] {
        let xml = with(schema, "arch=\"aarch64\" platform=\"macos\"");
        assert_eq!(
            words(&xml),
            (Some(pair("aarch64", "macos")), vec![]),
            "schema {schema}"
        );
    }
}

#[test]
fn neither_word_means_platform_independent() {
    for schema in ["2", "3"] {
        assert_eq!(
            words(&with(schema, "")),
            (Some((None, None)), vec![]),
            "schema {schema}"
        );
    }
}

#[test]
fn one_word_without_the_other_leaves_the_artifact_out() {
    for schema in ["2", "3"] {
        for alone in ["arch=\"x86_64\"", "platform=\"linux\""] {
            assert_eq!(
                words(&with(schema, alone)),
                (
                    None,
                    vec![(Field::Artifact, LeftOutReason::ArtifactArchPlatformUnpaired)]
                ),
                "{schema} {alone}"
            );
        }
        // control twin: the same artifact with both words stays
        assert!(
            words(&with(schema, "arch=\"x86_64\" platform=\"linux\""))
                .0
                .is_some()
        );
    }
}

#[test]
fn a_word_that_is_not_plain_leaves_the_artifact_out() {
    let long = "a".repeat(MAX_WORD_BYTES + 1);
    for bad in ["", "a b", "../etc", "1x", "ä", "a/b", "a;b", long.as_str()] {
        for (arch, platform) in [(bad, "linux"), ("x86_64", bad)] {
            let xml = with("2", &format!("arch=\"{arch}\" platform=\"{platform}\""));
            assert_eq!(
                words(&xml),
                (
                    None,
                    vec![(Field::Artifact, LeftOutReason::ArtifactBadArchPlatform)]
                ),
                "{arch:?} {platform:?}"
            );
        }
    }
    // control twins: the longest plain word and a dotted node name pass
    let longest = "a".repeat(MAX_WORD_BYTES);
    assert!(
        words(&with(
            "2",
            &format!("arch=\"{longest}\" platform=\"x.y-z_1\"")
        ))
        .0
        .is_some()
    );
}

#[test]
fn a_foreign_triple_is_only_a_word_here_and_the_consumer_maps_it() {
    // The shape of a triple is a plain word: this crate neither accepts it as a mapping nor refuses it.
    let xml = with("2", "arch=\"x86_64\" platform=\"x86_64-linux-gnu\"");
    assert_eq!(
        words(&xml),
        (Some(pair("x86_64", "x86_64-linux-gnu")), vec![])
    );
}

#[test]
fn schema_one_keeps_its_one_free_text_and_never_reads_arch() {
    assert_eq!(
        words(&with("1", "platform=\"x86_64-linux-gnu\"")),
        (Some((None, Some("x86_64-linux-gnu".into()))), vec![])
    );
    assert_eq!(
        words(&with(
            "1",
            "platform=\"free text, not a word\" arch=\"x86_64\""
        )),
        (Some((None, Some("free text, not a word".into()))), vec![]),
        "arch is no part of schema 1 and is not read"
    );
    assert_eq!(words(&with("1", "")), (Some((None, None)), vec![]));
}

/// Two attributes of one name on an artifact are not well-formed XML: the XML layer (the reader of `fs-format-appstream`) refuses
/// the whole file, so a first-wins reading can never happen and no artifact carries the one a publisher hid behind the other.
#[test]
fn a_doubled_arch_or_platform_attribute_refuses_the_file_and_each_single_one_reads() {
    for schema in ["1", "2", "3"] {
        let control = with(schema, "arch=\"aarch64\" platform=\"macos\"");
        assert!(read(&control).is_ok(), "control, schema {schema}");
        for doubled in [
            "arch=\"x86_64\" arch=\"aarch64\" platform=\"macos\"",
            "arch=\"x86_64\" platform=\"macos\" platform=\"linux\"",
            "platform=\"macos\" platform=\"macos\"",
            "arch=\"x86_64\" platform=\"macos\" arch=\"x86_64\"",
        ] {
            let result = read(&with(schema, doubled));
            assert!(
                matches!(
                    result,
                    Err(fs_format_package_catalog::ParseError::NotXml { .. })
                ),
                "schema {schema}: {doubled}: {result:?}"
            );
        }
    }
}
