# Changelog

Version = tag (number scheme 0.N.x: appending = x, a break = N). No tag is set by the work branch.

## Unreleased

- Added (AI-written, Claude Opus 5.5): `parse(&[u8], &CatalogLimits) -> Result<Catalog, ParseError>`, the package catalog read into `CatalogHead` (serial, expiry, schema 1 or 2, origin), `SoftwareOffer` (id, kind, texts, licence, homepage, hashed icon, media types, requirements, releases with artifacts, custom values) and `SoftwareDeclared`; values left out with a reason in `Catalog::left_out`. Built on `fs-format-appstream` 0.1 (its bounded reader). Rows on a copy of the real catalog and of the format-2 example, each refusal, each bound with a raised-bound twin, left-out values, and no-panic rows (cut files, deep nesting, huge numbers, noise).
