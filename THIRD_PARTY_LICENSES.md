# Third-party licenses

The Windows CLI distribution includes Plus Jakarta Sans under SIL OFL 1.1. See `fonts/OFL-PlusJakartaSans.txt`.

PDFium is distributed under BSD-3-Clause. The distribution includes its license in `LICENSE-PDFium` and the accompanying third-party licenses in `licenses-pdfium/`. Source distribution and version information are available in the [PDFium binary project](https://github.com/bblanchon/pdfium-binaries).

The CycloneDX SBOM accompanying the release identifies the Rust dependencies and their declared licenses. The resolved versions are also recorded in `Cargo.lock`. Notices and license files from those dependencies are collected in `licenses-rust/` in the Windows CLI distribution.

## Desktop installer

The desktop build uses the following unmodified packages under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/). Source archives for the exact versions used are available from crates.io.

| Package | Source archive |
| --- | --- |
| `cssparser 0.38.0` | [cssparser 0.38.0](https://static.crates.io/crates/cssparser/cssparser-0.38.0.crate) |
| `cssparser-macros 0.7.1` | [cssparser-macros 0.7.1](https://static.crates.io/crates/cssparser-macros/cssparser-macros-0.7.1.crate) |
| `dtoa-short 0.3.5` | [dtoa-short 0.3.5](https://static.crates.io/crates/dtoa-short/dtoa-short-0.3.5.crate) |
| `option-ext 0.2.0` | [option-ext 0.2.0](https://static.crates.io/crates/option-ext/option-ext-0.2.0.crate) |
| `selectors 0.41.0` | [selectors 0.41.0](https://static.crates.io/crates/selectors/selectors-0.41.0.crate) |

The installer includes this notice and the upstream notices for Svelte, Lucide, the Tauri JavaScript API, and the Tauri dialog plugin in `licenses-js/`. The exception in `deny.toml` is limited to the five listed package versions.
