# fs-format-package-catalog: the package catalog format read into typed values

`fs-format-package-catalog` is a small Rust library that reads the package catalog of FreeSynergy (an AppStream collection with our extensions, as written by the generator of the `Catalog` repository) from bytes into typed values: the root (`fs-serial`, `fs-expires`, `fs-schema`, `origin`), the offers with their kind, texts in every language, releases, artifacts (location, sha256, sizes, signature address), `<requires><id>`, custom values and the declared parts (`fs:fields.<kind>`, `fs:uses.<module>`). The XML is read by `fs-format-appstream` with its bounded reader for foreign data; this crate adds only the catalog part and holds every count and text to a bound (`CatalogLimits`). It is pure: bytes in, a `Catalog` or one `ParseError` (a closed list, each with its place) out, no clock, no file, no network. It does NOT check a signature or a digest, does not compare the serial with the last accepted one, does not compare the expiry with the clock, and does not decide which release is newest or what is installable: the serial and the expiry are only read and returned. Not yet read: the format directory element `<fs-directory>` (see CHECKLIST.md).

Pattern: Parser / Value Objects. Standard: AppStream (freedesktop) collection metadata with `<custom>` extensions. Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code; it is checked by tests.

## What the caller must still do

1. `Catalog::digest` is not a trust input; take the digest from the verify side and compare it there.
2. Every URL (locations, signature, icon, homepage) is only text as written. Use https only, and trust a downloaded file only through its sha256 (and the signature), never through the address.
3. The icon `fs-sha256` is shape-checked like an artifact checksum (exactly 64 lower-case hex digits, no surrounding white space); an icon with another hash is not read and is named in the left-out list (`IconBadSha256`). The caller still checks the downloaded icon against it.
4. Sizes (`download_size`, `installed_size`) are claims of the file: never preallocate or trust them; bound the download by your own limit.
5. `fs:uses.` and `fs:fields.` (declared parts) are claims of the publisher, never grants: a module is not given a right because a catalog says it uses it.
6. `format` and `platform` are words as written, not a closed list here: the consumer maps them through its own closed list and never uses them as a path or a command.
