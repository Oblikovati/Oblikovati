# Oblikovati.API M51 Update Contract Delta (`#4315`)

Status: Ready for upstream PR in `Oblikovati/Oblikovati.API` (`v0.170.0` minor
bump) and workspace pin update via `cargo xtask deps bump`. Per `ADR-0018`,
zero raw wire method strings or re-declared wire DTOs are placed inside
`/Oblikovati` prior to the released `Oblikovati.API` pin bump.

## Required `api/types` additions (`Apache-2.0`)

- `InstallOriginKind`: `LinuxDeb`, `LinuxRpm`, `LinuxPacmanAur`,
  `LinuxAppImage`, `LinuxStandalone`, `WindowsMsiPerUser`,
  `WindowsMsiPerMachine`, `WindowsPortable`, `MacOsAppBundle`,
  `MacOsHomebrewCask`.
- `UpdateChannel`: `Stable`, `Nightly`.
- `UpdatePhase`: `Idle`, `Checking`, `UpToDate`, `UpdateAvailable`,
  `Downloading`, `ReadyToApply`, `Applying`, `Failed`.
- `AvailableUpdateInfo`: `product_version`, `channel`, `published_at_unix`,
  `release_notes_sha256`, `package_manager_command` (optional).
- `UpdateStatusInfo`: `current_version`, `channel`, `origin`, `phase`,
  `available`, `staged_path`, `last_checked_unix`, `last_error`.

## Required `api/contract` interface

- `ApplicationUpdater`:
  - `update_status() -> Result<UpdateStatusInfo, Error>`
  - `check_for_updates() -> Result<UpdateStatusInfo, Error>`
  - `download_update() -> Result<UpdateStatusInfo, Error>`
  - `apply_update(privileged_pkg: bool) -> Result<UpdateStatusInfo, Error>`
  - `set_update_channel(channel: UpdateChannel) -> Result<UpdateStatusInfo, Error>`

## Required `api/wire` constants and DTOs

- `METHOD_APPLICATION_UPDATE_STATUS = "application.updateStatus"`
- `METHOD_APPLICATION_CHECK_UPDATES = "application.checkUpdates"`
- `METHOD_APPLICATION_DOWNLOAD_UPDATE = "application.downloadUpdate"`
- `METHOD_APPLICATION_APPLY_UPDATE = "application.applyUpdate"`
- `METHOD_APPLICATION_SET_UPDATE_CHANNEL = "application.setUpdateChannel"`
- Typed request/response DTO structs matching Go/Rust parity checks and
  `api/client` `ApplicationClient` helper methods.

## Post-release integration step

Once `Oblikovati/Oblikovati.API v0.170.0` is tagged and published:

1. Run `cargo xtask deps bump api 0.170.0 <commit-sha>`.
2. Wire the five `METHOD_APPLICATION_*` endpoints from `oblikovati_api::wire`
   into `crates/workspace/src/update_slice.rs` (`CheckForUpdatesSlice::wire_handler`)
   and `crates/head/src/runtime/display_host.rs`.
