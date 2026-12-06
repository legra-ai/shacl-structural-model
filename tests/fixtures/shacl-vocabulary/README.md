# Vendored W3C SHACL vocabularies

Development fixtures for `tests/vocabulary_census.rs`. They are not used at
runtime.

| File | Source | Retrieved | SHA-256 |
| --- | --- | --- | --- |
| `shacl.ttl` | <https://www.w3.org/ns/shacl.ttl> (SHACL 1.0 vocabulary, "Version from 2017-07-20"; served with `Last-Modified: Wed, 03 Sep 2025 18:39:04 GMT`) | 2026-11-16 | `0e5d8aea0eab98a072d4a02faaee1ee914ec99eab2ca473429726faed4a13f69` |
| `shacl12.ttl` | <https://raw.githubusercontent.com/w3c/data-shapes/eca5c9245f9c51d907d8bc2c08a7df4fd9dd149c/shacl12-vocabularies/shacl.ttl> (SHACL 1.2 working-group vocabulary, commit `eca5c924` of 2026-12-03) | 2026-12-06 | `f655043ed97d998bf4601a956c40365c4ca2c59d55b15ed35dc47961829135b9` |

Both files are copied byte for byte. The 1.0 file is kept because it still
declares the SHACL-JS terms the 1.2 vocabulary drops; the census reads the
union of both. To track a newer draft, replace `shacl12.ttl` from the newest
`w3c/data-shapes` commit, update this table, and classify any new term.
