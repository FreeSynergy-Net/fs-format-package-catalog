# Open work – fs-format-package-catalog

Open items for this repo (a library). Done = tick the line in the same commit that does the work.

1. [ ] The format directory element `<fs-directory>` (families, order, assignments) is not read: its schema is not written in the catalog format docs yet, and the AppStream reader drops unknown children of `<components>`. Decide where it is read (the AppStream reader keeps root children, or a reader here), then add `CatalogDirectory` with the read-time gates (unknown family or parent, cycle, wildcard media type, an assignment twice, key shape, size ceiling with a floor in code) and the refusal of unknown elements inside it.
2. [ ] Schema above 2 is refused (`UnknownSchema`). Confirm fail-closed for this reader, or read it as the highest known schema and say so.
3. [ ] A doubled id refuses the whole catalog (the former adapter only skipped the second one). Confirm.
4. [ ] The dependency `fs-format-appstream` is not in the index yet: builds use a local path patch. Switch to the registry version when it is published, with the lock from the registry.
5. [ ] `fs-format-appstream` depends on `fs-kernel-formats` and `fs-kernel-types` (its format declaration), so this crate has them transitively. Revisit when that part moves.
6. [ ] Mutants: the bound rows have a raised-bound twin; the refusals of schema, serial, id, doubled id, missing field and language have a control twin only (the same file without the fault passes), no mutant run (no mutation tool is installed here).
7. [ ] Consumer switch: the catalog service and fs-catalog-appstream read through this crate (offers, declared parts, serial, expiry); the trust, signature and digest parts stay with them.
8. [ ] CI workflows, `.fs/release.toml` and SECURITY.md as in the sibling format repos, before the first release.
