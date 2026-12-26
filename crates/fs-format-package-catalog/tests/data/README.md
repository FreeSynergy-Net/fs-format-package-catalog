# Test data

`catalog.xml` and `catalog.example.xml`: unchanged copies of `catalog.xml` and `examples/catalog.example.xml` of the repository
`FreeSynergy-Net/Catalog` at commit 733554f083041dc843d7842ffb024a18471e94d9 (the real catalog with 52 offers, and the example of
format 2 with `fs-schema="2"`). Both are files of the FreeSynergy project under MIT OR Apache-2.0, like this crate. The signature
`catalog.xml.asc` is not copied: this crate checks no signature.

The example is schema 2 without `fs-issued`: this crate refuses it (`MissingIssued`). The rows add `fs-issued="0"` and `fs-expires="1"` in memory (`tests/common/mod.rs`); the committed copy stays unchanged.
