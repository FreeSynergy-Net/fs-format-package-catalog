# Test data

`catalog.xml` and `catalog.example.xml`: unchanged copies of `catalog.xml` and `examples/catalog.example.xml` of the repository
`FreeSynergy-Net/Catalog` at commit 733554f083041dc843d7842ffb024a18471e94d9 (the real catalog with 52 offers, and the example of
format 2 with `fs-schema="2"`). Both are files of the FreeSynergy project under MIT OR Apache-2.0, like this crate. The signature
`catalog.xml.asc` is not copied: this crate checks no signature.

The unchanged example is schema 2 without `fs-issued` and with the one-text `platform="x86_64-linux-gnu"`: this crate refuses it (`MissingIssued`). `catalog.example.schema-2.xml` is the same file with exactly three replacements (checked by a row in `tests/common/mod.rs`): `fs-expires="0"` becomes `fs-issued="0" fs-expires="1"`, and every `platform="x86_64-linux-gnu"` becomes `arch="x86_64" platform="linux"`. The Catalog repository (`examples/catalog.example.xml`) needs the same change before it can be the example of schema 2 (CHECKLIST).
