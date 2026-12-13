# Suzaku extension for fontdue 0.9.4

This copy comes from the fontdue 0.9.4 crate at upstream revision
`b74746f111056dba7c30162b18403dd6b6f7edbd`. The published crate has SHA-256
`7894823fa221401399e2598f8b63f81ac77ff5c63248b7656779bff1632d7d3d`.
The original licenses and third-party notices accompany the sources.
The package uses the upstream Cargo.toml.orig with its readme field pointing
to this notice. Distribution images and repository tooling are omitted.

Suzaku changes src/font.rs and adds src/font/prepared.rs. PreparedGlyph
looks up one character and retains only that outline. The ordinary Font API
and the single-character API share the geometry, metrics and raster code.
This avoids compiling tens of thousands of unused outlines per CJK face.
The panel owns eviction. No font data ships with the project.

On upgrade, compare both paths for glyph coverage, metrics and pixel bytes
before refreshing the patch. Retire this copy when an upstream equivalent
can preserve the panel's raster and fallback behavior.
