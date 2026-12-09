# ADR-0049: Cross-platform installers, package repositories, and self-upgrade

Date: 2026-12-07. Status: Accepted for the Rust target design.
Implementation evidence: Milestone M51 (`#4312`–`#4320`, `#4288`).

Boundary: Native OS installers, hosted package repositories, channel identity,
OS shell/thumbnail registration, signed update feeds, and self-upgrade with
automatic rollback.
Owner: `oblikovati-updater`, `oblikovati-thumbnailer`, and `oblikovati-build`
(`cargo xtask release`).

## Context

[ADR-0013](ADR-0013-packaging-and-release.md) established channel separation,
bundled resources, release manifests, and native smoke checks, while deferring
concrete installer formats, package repositories, OS shell integration, and
self-upgrade verification to R9. [ADR-0045](ADR-0045-bounded-context-architecture.md)
and [ADR-0048](ADR-0048-vertical-slice-command-and-ui.md) completed the M50
bounded-context cutover, and [ADR-0028](ADR-0028-checked-native-image-reads.md)
and [ADR-0040](ADR-0040-first-class-cad-document-formats.md) define safe image
decoding and native document ownership.

Shipping raw archives alone forces CAD users into manual upgrades, breaks
system package managers when binaries overwrite `/usr`, leaves `.opd`/`.oad`/
`.odd`/`.ord`/`.oif`/`.obk` files without icons or previews, and lacks a
cryptographically verified rollback path.

## Decision

### 1. Package-manager ownership rule

Runtime updates are governed by `InstallOrigin`, detected by the dedicated
`oblikovati-updater` bounded context (`crates/updater`):

- **System-managed origins** (`LinuxDeb`, `LinuxRpm`, `LinuxPacmanAur`,
  `MacOsHomebrewCask`): Oblikovati MUST NOT overwrite binaries or system files
  behind the package manager's back. Updates are delivered through GPG-signed
  APT and DNF repositories, automated Arch AUR `PKGBUILD` updates, and a
  Homebrew Cask. The CLI (`oblikovati-cli update apply`) and declarative
  `Software Update` dialog present the exact native upgrade command (or invoke
  `pkexec` only when explicitly requested).
- **Self-managed origins** (`LinuxAppImage`, `LinuxStandalone`,
  `WindowsMsiPerUser`, `WindowsMsiPerMachine`, `WindowsPortable`,
  `MacOsAppBundle`): `oblikovati-updater` performs staged, dual-verified
  self-upgrade with atomic swap and automatic rollback to the previous working
  installation if smoke verification fails.

### 2. Dual-layer cryptographic verification

Every self-upgrade must pass two independent cryptographic layers before
execution:

1. **Cross-platform signed feed (Layer 1):** `update-manifest.json` is verified
   against a detached Ed25519 signature (`update-manifest.json.sig`) using
   pinned release public keys supporting seamless primary/secondary key
   rotation. Verification enforces channel match, monotonic four-field product
   version (`MAJOR.API.MINOR.PATCH[-nightly.YYMMDDHH]`), anti-replay timestamp
   floor, exact byte length, and `SHA-256` payload digest.
2. **Native OS code signature (Layer 2):**
   - Windows: Authenticode + RFC-3161 SHA-256 timestamp verified via
     `WinVerifyTrust` on every `.exe`, `.dll`, and `.msi`.
   - macOS: Hardened Runtime `codesign --verify --deep --strict` + Team ID and
     bundle ID match + Apple notarization and stapling on `.app`, `.dmg`, and
     `.pkg`.
   - Linux repositories: GPG-signed APT `InRelease`/`Release.gpg` with DEB822
     `Signed-By:` keyring, and GPG-signed RPM packages plus `repomd.xml.asc`.

### 3. Side-by-side channel identity

Stable and nightly/preview channels install side by side with zero file,
registry, or configuration collisions (extending [ADR-0013](ADR-0013-packaging-and-release.md)):

| Identity field | `stable` | `nightly` |
| --- | --- | --- |
| Package / CLI name | `oblikovati` | `oblikovati-nightly` |
| AUR package | `oblikovati-bin` | `oblikovati-nightly-bin` |
| Desktop App ID / Reverse DNS | `org.oblikovati.Oblikovati` | `org.oblikovati.Oblikovati.Nightly` |
| macOS bundle name | `Oblikovati.app` | `Oblikovati Preview.app` |
| macOS `CFBundleIdentifier` | `org.oblikovati.app` | `org.oblikovati.preview` |
| Windows MSI `UpgradeCode` | `{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E01}` | `{8A4F2C1E-6B3D-4E91-9A02-7D1F5B8C4E02}` |
| User config directory | `oblikovati` | `oblikovati-nightly` |
| Release tag prefix | `rust-v<version>` | `rust-nightly-<version>-<sha12>` |

### 4. Native installer formats and shell integration

- **Linux (`x86_64`, `aarch64`):** FHS-compliant `.deb`, `.rpm`, and portable
  `.AppImage`, placing private Martensite libraries in `/usr/lib/<pkg>/` with
  `$ORIGIN/../lib/<pkg>` `RUNPATH` so system OpenCASCADE libraries never
  collide. Ships FreeDesktop `.desktop`, Shared MIME-info XML, AppStream
  MetaInfo, hicolor icons, and the `oblikovati-thumbnailer` binary (`#4288`).
- **Windows (`x86_64`, `aarch64`):** Dual-scope WiX `.msi` defaulting to
  per-user zero-UAC (`ALLUSERS=2`, `MSIINSTALLPERUSER=1` under
  `%LOCALAPPDATA%\Programs\Oblikovati`) while supporting silent per-machine
  enterprise deployment (`ALLUSERS=1` under `%ProgramFiles%\Oblikovati`), plus
  `winget` manifests and the out-of-process `IInitializeWithStream` COM
  thumbnail provider (`oblikovati_thumbnail_provider.dll`).
- **macOS (`universal` `x86_64` + `arm64`):** Signed, notarized, and stapled
  `.dmg` and `.pkg` installers plus Homebrew Cask, declaring all six document
  UTIs and embedding the sandboxed Quick Look `OblikovatiThumbnailExtension.appex`.

### 5. Bounded-context and `cargo xtask` spine discipline

- `oblikovati-updater` and `oblikovati-thumbnailer` are registered in
  `tools/build/src/archguard/rules.rs` with `allows_martensite = false`,
  `forbids_imgui = true`, `unused_crate_dependencies = "deny"`, and `> 80%`
  standalone production line coverage.
- All packaging, manifest signing, repository generation, and upgrade/rollback
  verification live in `oblikovati-build` (`cargo xtask release ...`). GitHub
  Actions workflows remain thin callers.

## Interfaces and invariants

- `packaging/resources/` contains the complete, checked-in desktop resource
  inventory verified by `tools/build/src/packaging.rs::resources()`.
- `update-manifest.json` schema v1 is deterministic JSON with canonical
  detached Ed25519 signature bytes encoded as Base64.
- `oblikovati-updater` injects filesystem, HTTP transport, clock, and native
  signature verifier traits; production code forbids `unsafe` outside a single
  audited platform boundary for Windows `WinVerifyTrust`.
- Every native document extension (`.opd`, `.oad`, `.odd`, `.ord`, `.oif`,
  `.obk`) resolves consistent MIME types, UTIs, ProgIDs, icons, and streaming
  `previewPicture` thumbnails checked under [ADR-0028](ADR-0028-checked-native-image-reads.md).

## Alternatives and consequences

- **Direct in-place overwrite on Linux:** Rejected because mutating files owned
  by `dpkg`, `rpm`, or `pacman` corrupts package databases and fails under
  non-root permissions.
- **Per-machine-only Windows MSI:** Rejected because CAD engineers without
  local administrator rights would hit UAC prompts on every self-upgrade.
- **Unverified JSON update feeds:** Rejected because TLS alone does not protect
  against mirror compromise or downgrade replay attacks.

## Legacy disposition

Extends [ADR-0012](ADR-0012-build-and-validation.md),
[ADR-0013](ADR-0013-packaging-and-release.md),
[ADR-0028](ADR-0028-checked-native-image-reads.md),
[ADR-0040](ADR-0040-first-class-cad-document-formats.md),
[ADR-0045](ADR-0045-bounded-context-architecture.md), and
[ADR-0048](ADR-0048-vertical-slice-command-and-ui.md). Replaces ad-hoc Go
release scripts and unsigned archive assumptions with a single Rust release
spine.

## Validation required

- `cargo xtask docs` verifies zero broken links and `< 500` line limits.
- `cargo xtask release sign-manifest` and `verify-manifest` round-trip valid
  manifests and reject tampered payloads, wrong channels, downgraded versions,
  replayed timestamps, and untrusted keys.
- `cargo xtask archguard` and `cargo xtask cov` verify `> 80%` standalone
  coverage on `oblikovati-build`, `oblikovati-updater`, and
  `oblikovati-thumbnailer`.
- Cross-platform CI executes install, `vN -> vN+1` upgrade, fault-injected
  rollback, thumbnail generation, and clean uninstall checks (`#4320`).
