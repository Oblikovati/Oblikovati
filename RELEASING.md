# Building and releasing Oblikovati Rust

The workflows replace the Go build, test, package, and publish commands on the
`rust` branch. They implement [ADR-0012](architecture/decisions/ADR-0012-build-and-validation.md)
and [ADR-0013](architecture/decisions/ADR-0013-packaging-and-release.md).
[Issue #3560](https://github.com/Oblikovati/Oblikovati/issues/3560) tracks this port.

Pushes to `rust` and `rust-work` run the Rust CI gate and native build matrix.
New runs cancel older CI runs on the same branch or pull request.
An unsigned manual package build accepts a commit on either branch. Signed
packages and publication require a commit on `rust`; they also require released
dependencies and the existing publication checks.

The application port is incomplete. The Cargo workspace contains the build tool,
model/storage/session foundations, a CLI, and a native head with saved prism
display and camera navigation. Dear ImGui controls create Parts, start and finish
sketches, draw rectangles, and edit driving parameters. The complete cube UI
journey, ribbon parity, and native file dialogs remain open. A passing gate tests
the code that exists.
Application package and publication preflight checks must fail until the real
application, released dependencies, resources, and native acceptance tests exist.

## Local commands

Install Rust with rustup, Node.js 24.15.0, npm, Git, Make, curl, and tar. Native
Go add-in fixtures also require Go 1.27.0 and a C compiler. The
repository pins Rust 1.101.0, including rustfmt, Clippy, and LLVM tools.
`make tools` installs the locked npm tools, cargo-llvm-cov 0.9.1, actionlint
1.7.7, and Kache 2.0.0. The downloaded archives have checked-in SHA-256 pins.
Make build commands use the bounded compiler cache by default. See the
[cache commands and measurements](architecture/rust-port/implementation-build-cache.md)
for worktree sharing and the `BUILD_CACHE=off` option.

Windows source dependency checkouts require Git long-path support:
`git config --global core.longpaths true`. The shared CI setup enables it before
Cargo fetches the kernel source.

Linux x86_64 CI prepares Vulkan validation and lavapipe through the installer in
the pinned Martensite source. `cargo xtask native-validation CACHE ENVIRONMENT`
verifies the source against `Cargo.lock`, then writes the installer's environment
settings to `ENVIRONMENT` in GitHub environment-file format. The kernel owns the
archive URLs and checksums. Xvfb tests select the local XIM provider explicitly.

The pinned lavapipe library also needs the Ubuntu 24.04 packages `libllvm20` and
`libdisplay-info1`. Install them with the native build dependencies; installing
Mesa drivers alone does not supply `libdisplay-info.so.1`. A clean Ubuntu
container reproduced the incompatible-driver failure without that library and
completed the native smoke run after it was installed. Linux ARM64 runtime
qualification remains open in
[Martensite #388](https://github.com/Oblikovati/Martensite/issues/388).

```sh
make tools
make gate
make build
make test
make lint
make docs-lint
cargo xtask version stable
cargo xtask version nightly
cargo xtask matrix
```

`make gate` discovers every `Cargo.toml` outside generated directories, asks
Cargo for each workspace, and checks every member with `--locked`. It runs
builds, formatting, Clippy with warnings denied, all-target/all-feature tests,
separate documentation tests, per-package production line coverage greater
than 80%, duplication below 3%, Markdown/link checks, SPDX/license checks,
workflow validation, and `git diff --check`. It rejects sibling source overrides
and kernel imports outside the adapter/viewport boundary.

Coverage excludes test source under a package's `tests/` directory. It includes
all production source, including this build tool and its command entry point.
Unit tests live in separate files to keep their lines out of the production
percentage. Duplication measures Rust production source with the same test
exclusion; generated output and installed tools are excluded. Reports go to
`target/quality/`. These measures are not application behavior coverage.

Set `package.metadata.oblikovati.requires-display = true` on crates that need a
display. `oblikovati` always requires one on Linux. A missing required
display is an error. When no physical display is available, retain the Xvfb
server state between the suite's independent clients:

```sh
xvfb-run -a -s "-screen 0 1920x1080x24 -noreset" make gate
```

Native CI checks every target below; a local Linux pass is not a macOS or
Windows runtime result.

This host's installed Vulkan validation layer 1.3.275 crashes during concurrent
device use. Local acceptance uses the official Ubuntu layer 1.4.321.0-1, kept
under ignored `.tools/vulkan-validation-1.4.321/`, with its manifest naming the
absolute library path. Validation stays enabled and tests stay concurrent:

```sh
VK_LAYER_PATH="$PWD/.tools/vulkan-validation-1.4.321/layers" \
  CARGO_NET_OFFLINE=true make gate
```

The [native stress report](architecture/rust-port/diagnostic-startup-native-crash.md)
records package provenance, the failing stack, and the comparison. This is a
local test-tool selection; it does not change system libraries or the released
Martensite pin. Windows and macOS native runtime acceptance remains incomplete.

## Dependency ownership

**Oblikovati.API and Martensite each test, package, and publish their own
releases.** Application CI does not run their private test suites, publish their
packages, or read sibling working trees. It tests application integration with
their released Rust crates.

Update `release.toml`, the Cargo dependency declarations, and `Cargo.lock` in a
reviewed dependency change. Each owner pin records its version and full release
commit. Cargo Git dependencies must resolve to that exact release commit. The
preflight check requires a published, stable `vVERSION` GitHub release and
published API crate artifacts. Martensite qualification uses its schema-2
package catalog and complete source workspace; independently versioned toolkit
crates need not all be reattached to each product release. Annotated tags are
resolved to their commit before comparison. All consumed Martensite toolkits
must resolve to the same owner release and commit.

The API repository owns Go/Rust contract synchronization, examples, and wiki
gates. The kernel repository owns geometry, oracle, and kernel-package gates.
The application still owns its API/host inventory, kernel integration, feature,
live GUI, and installation tests. `release.toml` records the current released
kernel target; an unpublished local revision is not a release pin. See the
[0.13 qualification record](architecture/rust-port/implementation-martensite-0-13.md)
for the candidate's checks and remaining blockers.
Product publication remains blocked by the R9 readiness fields.

## Product version

The product label remains `MAJOR.API.MINOR.PATCH`. Cargo package versions remain
three-component SemVer. `product.major` in `release.toml` replaces `version.yaml`.
The API field concatenates three decimal components, each padded to at least
two digits: `0.2.0` becomes `000200`; `0.154.0` becomes `0015400`.

Reachable `rust-v…` tags seed the version. `feat` or a breaking change increments
MINOR and resets PATCH. `fix`, `perf`, `revert`, and unknown subjects increment
PATCH. Documentation/build-only changes hold the version. A major/API change
starts a new line, with the bump measured since the preceding Rust release.
Nightlies append `-nightly.YYMMDDHH` in UTC. Go `v…` tags never seed Rust history.
Git errors fail version calculation; they cannot silently return a fresh version.

## Workflow and artifact matrix

| Workflow | Trigger and result |
| --- | --- |
| `ci.yml` | PRs to `rust`, pushes to `rust`, and reusable calls. Full Linux gate and six native Rust build/test jobs (filterable via `platform`). |
| `build.yml` | Reusable call or manual development build of an exact commit on `rust` for `all`, `linux`, `windows`, or `macos`. Runs the full shared + platform + BDD test corpus and native package/upgrade smoke tests for the selected platform. |
| `nightly-linux.yml` | Six-hour schedule or manual Linux preview release. Inactive unless `RUST_PREVIEW_ENABLED=true`. Skips a commit that already has a Linux preview unless `force=true`. |
| `nightly-windows.yml` | Six-hour schedule or manual Windows preview release. Inactive unless `RUST_PREVIEW_ENABLED=true`. Skips a commit that already has a Windows preview unless `force=true`. |
| `nightly-macos.yml` | Six-hour schedule or manual macOS preview release. Inactive unless `RUST_PREVIEW_ENABLED=true`. Skips a commit that already has a macOS preview unless `force=true`. |
| `release-linux.yml` | Manual stable Linux release from `rust`; requires `RUST_STABLE_ENABLED=true`. |
| `release-windows.yml` | Manual stable Windows release from `rust`; requires `RUST_STABLE_ENABLED=true`. |
| `release-macos.yml` | Manual stable macOS release from `rust`; requires `RUST_STABLE_ENABLED=true`. |
| `publish.yml` | Internal reusable publisher. Verifies platform packages and checksums, creates or updates the release, and merges live channel feeds (`merge-feeds`) without clobbering sibling platforms. |

| Target | Native runner | CLI archive | Native installers & desktop packages |
| --- | --- | --- | --- |
| Linux x86-64 | Ubuntu 24.04 | tar.gz | `.deb`, `.rpm`, `.AppImage` |
| Linux arm64 | Ubuntu 24.04 arm64 | tar.gz | `.deb`, `.rpm` |
| Windows x86-64 MSVC | Windows 2025 | zip | `.msi` (per-user default + per-machine), `.zip` |
| Windows arm64 MSVC | Windows 11 arm64 | zip | `.msi` (per-user default + per-machine) |
| macOS x86-64 | macOS 26 Intel | tar.gz | Universal `.dmg`, `.pkg`, `.zip` (combined with arm64) |
| macOS arm64 | macOS 26 | tar.gz | Universal `.dmg`, `.pkg`, `.zip` (combined with x86-64) |

Release Manifest v2 (`distribution.rs`) requires all 17 cross-platform packages
and `checksums.txt`. Channel identities (`tools/build/src/channel.rs`,
[ADR-0049](architecture/decisions/ADR-0049-cross-platform-installers-repositories-and-self-upgrade.md))
isolate `stable` (`oblikovati`, `Oblikovati.app`, `org.oblikovati.app`) from
`nightly` (`oblikovati-nightly`, `Oblikovati Preview.app`,
`org.oblikovati.preview`) side by side across package names, desktop IDs,
Windows `UpgradeCode`s, and user configuration directories.

## Native installers, package repositories, and self-upgrade

Users install Oblikovati through their platform's native channel:

- **Debian / Ubuntu (APT):** install `oblikovati-archive-keyring` + DEB822
  `Signed-By:` source, then `sudo apt update && sudo apt install oblikovati`.
- **Fedora / RHEL / openSUSE (DNF):** add the GPG-signed `oblikovati.repo`,
  then `sudo dnf install oblikovati`.
- **Arch Linux (AUR):** `yay -S oblikovati-bin` (or `oblikovati-nightly-bin`).
- **Windows (`winget` / `.msi`):** `winget install Oblikovati.Oblikovati` or
  run `oblikovati-<version>-windows-amd64.msi` (zero-UAC per-user default;
  `msiexec /i ... ALLUSERS=1` for per-machine enterprise installs).
- **macOS (Homebrew / `.dmg` / `.pkg`):** `brew install --cask oblikovati`,
  drag `Oblikovati.app` from the universal `.dmg`, or deploy the universal
  `.pkg` via MDM. Run `oblikovati-cli shell install-path` to link the CLI.
- **In-app / CLI updates:** `oblikovati-cli update status|check|download|apply|rollback`
  or `Help > Check for Updates` (`Ctrl+Shift+U`) respects package-manager
  ownership and uses Ed25519-signed `update-manifest.json` + OS signature checks
  with atomic rollback.

Release operators drive repository generation, signing, and upgrade checks via
`cargo xtask release`:

```sh
cargo xtask release sign-manifest update-manifest.json --key-file release.key --out update-manifest.json.sig
cargo xtask release verify-manifest update-manifest.json --sig update-manifest.json.sig --pubkey release.pub --channel stable
cargo xtask release apt-repo stable --in dist --out repo/apt --gpg-key "$GPG_KEY_ID"
cargo xtask release rpm-repo stable --in dist --out repo/rpm --gpg-key "$GPG_KEY_ID"
cargo xtask release aur stable --version "$VERSION" --out repo/aur --x86-url ... --x86-sha256 ... --arm-url ... --arm-sha256 ...
cargo xtask release winget stable --version "$VERSION" --out repo/winget --x64-url ... --x64-sha256 ... --arm64-url ... --arm64-sha256 ...
cargo xtask release homebrew-cask --version "$VERSION" --dmg "dist/oblikovati-${VERSION}-macos-universal.dmg" --out repo/homebrew
cargo xtask release verify-upgrade --from "$VERSION" --platform linux --dist dist
```

## Application integration contract

The `oblikovati-cli` package builds the `oblikovati-cli` executable. The desktop
composition-root package, `oblikovati-head`, builds the GUI executable
`oblikovati`. Packaging verifies both Cargo targets and uses these executable
names for archives, desktop launchers, macOS bundles and signing.
The packaging build passes
`OBLIKOVATI_BUILD_MANIFEST` and `SOURCE_DATE_EPOCH`. The application build script
must embed that manifest, declare it as a rebuild input, and make `--version`
report the product version. Do not stamp only the Cargo tool version.

The manifest records the application commit/product version, Rust toolchain,
API version/commit, Martensite version/commit, document schema, reference-key
scheme, and C ABI identifier. Final release metadata also records every package
SHA-256. Downloads with extra, duplicate, empty, missing, or changed artifacts
are rejected. Intermediate macOS stages are not publication inputs.

Supply the required files under the resource directory in `release.toml`:
`icons/oblikovati.png`, `icons/Oblikovati.icns`, `fonts/`, `shaders/`, `templates/`,
`catalogs/`, and `NOTICES`. Each must contain real content. The Go icon generator
is no longer a build dependency. Native Windows dependencies must be available
beside the target's release binaries so the recursive PE import check can bundle
them. Linux resolves linked libraries and macOS relocates all non-system dylibs.

Add `packaging/smoke/TARGET.sh` for each target. It receives the installed package
directory, runs with that directory as its working directory, and must stress
the installed application and add-ins without a sibling checkout. A script for
a GUI target must drive MCPBridge and retain screenshots and model assertions.
For the universal macOS check, the directory is the assembled `.app`. Test
installation, library lookup, resources, file associations, updates, and rollback.
No placeholder smoke scripts are provided.

The Linux AppImage tool must have an HTTPS URL and SHA-256 pin in
`release.toml`. Distribution also needs pinned and licensed native SDK inputs;
the current apt/brew CI setup is a development environment, not an R9 native
dependency receipt. No package has native application acceptance yet.

## Enable publication after R9

1. Complete and review the application, API/host, kernel integration, native
   package, both-language add-in, installation, update, and rollback evidence.
2. Fill the released dependency pins, compatibility identifiers, resources,
   native tool pins, and smoke tests. Set `product.publication-ready=true` only
   with that evidence. `make release-check` must pass from clean source.
3. Configure the `rust-release` GitHub environment and the release secrets.
   Repository maintainers decide its reviewer and branch protection policy.
4. Enable `RUST_PREVIEW_ENABLED` for isolated previews. Enable
   `RUST_STABLE_ENABLED` only when stable Rust distribution is accepted.

Required macOS secrets are `MACOS_CERT_P12_BASE64`, `MACOS_CERT_PASSWORD`,
`MACOS_AC_APPLE_ID`, `MACOS_AC_PASSWORD`, `MACOS_AC_TEAM_ID`, and
`DEVELOPER_ID_INSTALLER` (for `.pkg`). Required Windows Authenticode secrets are
`WINDOWS_CERT_PFX_PATH`, `WINDOWS_CERT_PASSWORD`, and optional
`WINDOWS_TIMESTAMP_URL`. Signed Linux repositories and `update-manifest.json`
additionally require the repository GPG key and offline Ed25519 release key.
Publication fails if any required credential or platform is absent. Development
builds do not require signing. Signing uses a temporary keychain on macOS, signs
inside-out (dylibs, sandboxed `.appex`, CLI/GUI binaries, `.app`, `.dmg`, `.pkg`),
submits notarization, staples, and verifies with Gatekeeper `spctl`.

Previews use immutable `rust-nightly-VERSION-COMMIT` tags. Stable Rust releases
use `rust-vVERSION`. Neither replaces `nightly`, a Go `v…` tag, or GitHub's Go
latest stable release. No old release is deleted by this pipeline. Stable
promotion rebuilds the selected `rust` commit and runs the complete checks; it
does not relabel an unchecked preview. A later Go retirement/update-channel
switch is a separate, tested R9 change.

To roll back a preview, reinstall its earlier immutable package and restore the
untouched project/configuration copies. Do not overwrite a Go-readable design
with a new schema. The repository contains no automatic production migration.

## Git hygiene

`.gitignore` covers root and nested Cargo output, downloaded tools, npm installs,
coverage/profiling files, distribution and macOS staging, local overrides,
signing keychains/certificates, and editor/OS files. Commit `Cargo.lock`,
`package-lock.json`, shared `.cargo/config.toml`, workflow files, and
`release.toml`. Never add a local dependency override to a release commit.
