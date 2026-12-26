//! Rows on the bounds of the writer: it keeps the limits of the reader, each with a raised-bound twin.

mod common;

use common::writing::{example, limits, read, round_trip, written};
use fs_format_package_catalog::{WriteError, parse, write};

/// A catalog whose first offer has the title `title` (raw text of the file, so at most the bound after decoding).
fn titled(title: &str) -> fs_format_package_catalog::Catalog {
    let xml = common::good(&format!(
        "<component type=\"addon\"><id>a</id><name>{title}</name><summary>s</summary></component>"
    ));
    read(xml.as_bytes())
}

#[test]
fn texts_of_exactly_the_bound_round_trip() {
    let bound = limits().max_text_bytes();
    round_trip(&titled(&"t".repeat(bound)));
    // a description is measured as the markup: `<p>` and `</p>` are 7 bytes of it
    let fits = "d".repeat(bound - 7);
    let xml = common::good(&common::component(
        "a",
        &format!("<description><p>{fits}</p></description>"),
    ));
    round_trip(&read(xml.as_bytes()));
}

#[test]
fn a_text_that_fits_as_a_title_but_not_as_markup_is_refused_and_its_twin_passes() {
    // The value is built by hand (the reader never gives such a value): a title of exactly the bound used as a description is
    // 7 bytes too long once written as `<p>...</p>`, and the reader would refuse the file.
    let bound = limits().max_text_bytes();
    let mut catalog = titled(&"t".repeat(bound));
    catalog.offers[0].description = catalog.offers[0].title.clone();
    assert!(matches!(
        write(&catalog, &limits()),
        Err(WriteError::OverBound { limit, .. }) if limit == bound
    ));
    let raised = limits().with_max_text_bytes(bound + 7);
    let bytes = write(&catalog, &raised).expect("control twin: the raised bound writes");
    assert_eq!(
        parse(&bytes, &raised).expect("reads").offers,
        catalog.offers
    );
}

#[test]
fn escaping_counts_toward_the_bound_of_a_description() {
    // One `&` is one byte in a title and five (`&amp;`) in the markup that is written.
    let bound = limits().max_text_bytes();
    let amps = |count: usize| titled(&"&amp;".repeat(count));
    let mut catalog = amps(bound / 5);
    catalog.offers[0].description = catalog.offers[0].title.clone();
    assert!(matches!(
        write(&catalog, &limits()),
        Err(WriteError::OverBound { .. })
    ));
    let mut fits = amps((bound - 7) / 5);
    fits.offers[0].description = fits.offers[0].title.clone();
    round_trip(&fits);
}

#[test]
fn counts_and_size_are_bounded_each_with_a_raised_twin() {
    let catalog = example();
    for (tight, raised) in [
        (
            limits().with_max_components(2),
            limits().with_max_components(3),
        ),
        (limits().with_max_releases(1), limits().with_max_releases(2)),
        (
            limits().with_max_artifacts(1),
            limits().with_max_artifacts(2),
        ),
        (
            limits().with_max_custom_values(10),
            limits().with_max_custom_values(20),
        ),
    ] {
        assert!(
            matches!(write(&catalog, &tight), Err(WriteError::OverBound { .. })),
            "{tight:?}"
        );
        assert!(write(&catalog, &raised).is_ok(), "{raised:?}");
    }
    let size = written(&catalog).len();
    assert!(matches!(
        write(&catalog, &limits().with_max_bytes(size - 1)),
        Err(WriteError::TooBig { bytes, limit }) if bytes == size && limit == size - 1
    ));
    assert!(write(&catalog, &limits().with_max_bytes(size)).is_ok());
}

#[test]
fn an_artifact_with_an_own_format_equal_to_the_default_keeps_no_inherited_signature() {
    // The offer names a `fs:signature`; this artifact names `fs-format="tar.gz"` (the default) and no signature of its own, so
    // the reader gives it none. The writer must say the format again, or the next read would give it the offer's signature.
    let sha = "ab".repeat(32);
    let artifact = format!(
        "<artifact type=\"binary\" fs-format=\"tar.gz\"><location>https://x/a</location><checksum type=\"sha256\">{sha}</checksum><size type=\"download\">1</size></artifact>"
    );
    let inner = format!(
        "<releases><release version=\"1\"><artifacts>{artifact}</artifacts></release></releases><custom><value key=\"fs:signature\">https://x/s.asc</value></custom>"
    );
    let catalog = read(common::good(&common::component("a", &inner)).as_bytes());
    assert_eq!(catalog.offers[0].releases[0].artifacts[0].signature, None);
    let bytes = round_trip(&catalog);
    assert!(
        String::from_utf8(bytes)
            .expect("UTF-8")
            .contains("fs-format=\"tar.gz\"")
    );
}
