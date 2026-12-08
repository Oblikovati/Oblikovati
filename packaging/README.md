# Native package inputs

See [RELEASING.md](../RELEASING.md#application-integration-contract) and
[ADR-0049](../architecture/decisions/ADR-0049-cross-platform-installers-repositories-and-self-upgrade.md)
for required resources, channel identities, signed update manifests, and native
smoke tests.

## Bundled resources (`packaging/resources/`)

- `icons/`: application artwork (`oblikovati.svg`, `oblikovati.png`,
  `oblikovati.ico`, `Oblikovati.icns`), `hicolor/` PNG/SVG matrix, and
  per-document-type icons (`documents/{opd,oad,odd,ord,oif,obk}.*`).
- `fonts/`: bundled UI and CAD symbol fonts (`Inter`, `JetBrains Mono`,
  `OblikovatiSketchSymbols`) with their `LICENSE-*.txt` notices.
- `shaders/`: viewport diagnostic shader manifests and WGSL sources.
- `templates/`: schema-3 starter templates for `.opd`, `.oad`, `.odd`, `.ord`,
  and `.oif` documents.
- `catalogs/`: canonical default material and appearance catalog.
- `linux/`: FreeDesktop `.desktop` entry, Shared MIME-info XML
  (`org.oblikovati.xml`), thumbnailer descriptor (`oblikovati.thumbnailer`),
  and AppStream MetaInfo (`org.oblikovati.Oblikovati.metainfo.xml`).
- `NOTICES`: third-party license attributions.

Packaging fails by name via `tools/build/src/packaging.rs::resources()` when
any required input is missing or empty.

## Native installers & repository pipelines (`M51`)

- **Linux (`.deb`, `.rpm`, `.AppImage`, APT, DNF, AUR):**
  `tools/build/src/linux_pkg/` and `tools/build/src/linux_repo/` (`cargo xtask release apt-repo|rpm-repo|aur`).
- **Windows (`.msi`, `winget`):** `tools/build/src/windows_msi/`
  (`cargo xtask release winget`, per-user zero-UAC default + per-machine enterprise).
- **macOS (`.dmg`, `.pkg`, Homebrew Cask):** `tools/build/src/macos.rs`,
  `tools/build/src/macos_pkg/`, and `packaging/macos/ThumbnailExtension/`
  (`cargo xtask release mac-bundle|homebrew-cask`).
- **Update manifest & upgrade verification:**
  `cargo xtask release sign-manifest|verify-manifest|verify-upgrade`.
