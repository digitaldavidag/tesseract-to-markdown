# Tesseract to Markdown recovery instructions

This Rust CLI and library converts Tesseract TSV into Markdown. GitHub Actions publishes platform-specific archives and `SHA256SUMS`. Original scans, OCR TSV inputs and rendered Markdown are managed by the calling workflow.

1. Identify the last working release tag, binary target and input fixture. Preserve source scans, TSV and existing outputs in their authorized project storage.
2. Download the matching release archive and `SHA256SUMS` from [GitHub releases](https://github.com/digitaldavidag/tesseract-to-markdown/releases). Verify the archive hash and extract to a separate location. If artifacts are unavailable, restore the tagged checkout, toolchain and `Cargo.lock`, and rebuild with `cargo build --release --locked`.
3. Run `cargo test --locked` from the restored source. Convert the synthetic invoice fixture from [the fixture guide](../../fixtures/README.md) and check row order, numeric alignment, blank leading cells and original OCR wording. The [README](../../README.md) documents platform installation and CLI flags.
4. Point the consuming job at the verified binary. For a bad upgrade, pin the previous release and reprocess only affected derived outputs with the original inputs and flags. Compare the output before replacing any existing Markdown.

Keep the release tag and checksum with each batch's provenance. Recovery of input scans and TSV depends on the calling project's saved originals and retention.
