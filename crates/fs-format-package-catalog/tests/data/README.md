# Test data

`catalog.xml` and `catalog.example.xml`: unchanged copies of `catalog.xml` and `examples/catalog.example.xml` of the repository
`FreeSynergy-Net/Catalog` at commit 733554f083041dc843d7842ffb024a18471e94d9 (the real catalog with 52 offers, and the example of
format 2 with `fs-schema="2"`). Both are files of the FreeSynergy project under MIT OR Apache-2.0, like this crate. The signature
`catalog.xml.asc` is not copied: this crate checks no signature.

The unchanged example is schema 2 without `fs-issued` and with the one-text `platform="x86_64-linux-gnu"`: this crate refuses it (`MissingIssued`). `catalog.example.schema-2.xml` is the same file with exactly three replacements (checked by a row in `tests/common/mod.rs`): `fs-expires="0"` becomes `fs-issued="0" fs-expires="1"`, and every `platform="x86_64-linux-gnu"` becomes `arch="x86_64" platform="linux"`. The Catalog repository (`examples/catalog.example.xml`) needs the same change before it can be the example of schema 2 (CHECKLIST item 11).

Written by the crate (checked byte for byte by rows in `tests/writer.rs`): `catalog.example.schema-2.written.xml` is the writer's output for `catalog.example.schema-2.xml`; the normalisations between the two (screenshots are not in the typed value, root and artifact attribute order, one paragraph per description language, `<provides>` after `<releases>`) are listed in the row `the_example_equals_the_output_modulo_the_documented_normalisations`. `schema1.input.xml` is a hand-made schema 1 catalog (escaping, non-ASCII, a version bound, an artifact with its own format and signature) and `schema1.written.xml` its output.

`profiles/ios.toml` and `profiles/linux.toml`: test copies of platform profiles (data read by `PlatformProfile::from_toml`); the profiles of the project are data of the Catalog repository.
