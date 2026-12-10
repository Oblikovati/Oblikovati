// SPDX-License-Identifier: GPL-2.0-only
//! Real CLI, thumbnailer, signed-manifest, and `oblikovati-updater` swap/rollback verification steps.

use super::verify_upgrade::{
    ToolBinaries, UpgradePlatform, VerifyUpgradeOptions, next_patch_version,
};
use crate::{
    channel::Channel,
    distribution::sha256,
    executable_names::CLI_BINARY,
    packaging::copy_file,
    process::{BuildResult, Runner, execute},
    release_config::ReleasedDependency,
    tree::{read_text, write_text},
    update_manifest::{
        PinnedKeys, UPDATE_MANIFEST_FORMAT, UpdateArtifact, UpdateManifest, VerificationPolicy,
        public_key_hex, sign_manifest_file, verify_manifest_file,
    },
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) const PNG_MAGIC: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];

/// Valid schema-v3 `.opd` document with a real Base64 2x2 white RGB `previewPicture`.
const VALID_OPD_FIXTURE: &str = "\
schemaVersion: 3
documentType: 1
displayName: Verify Upgrade Bracket
partModelStates:
  members:
    - id: 1
      name: Primary
  active: 1
  scope: SingleMember
model:
  properties: []
previewPicture:
  width: 2
  height: 2
  rgb: ////////////////
";

pub(super) struct SignedManifestBundle {
    pub(super) manifest_path: PathBuf,
    pub(super) sig_path: PathBuf,
    pub(super) pubkey: String,
    pub(super) channel: Channel,
}

pub(super) fn stage_user_design_and_addin(work: &Path) -> BuildResult<PathBuf> {
    let design = work.join("user-data/bracket.opd");
    write_text(&design, VALID_OPD_FIXTURE)?;
    let addin_yaml = work.join("user-data/addins/sample-c-abi.yaml");
    write_text(
        &addin_yaml,
        "id: org.oblikovati.sample-addin\nabi: v1\nlibrary: sample-c-abi.bin\n",
    )?;
    write_text(
        &work.join("user-data/addins/sample-c-abi.bin"),
        "OBK-C-ABI-V1",
    )?;
    Ok(design)
}

pub(super) fn verify_cli_and_thumbnailer(
    root: &Path,
    runner: &dyn Runner,
    tools: &ToolBinaries,
    design: &Path,
    work: &Path,
) -> BuildResult<()> {
    let (cli_s, design_s) = (tools.cli.to_string_lossy(), design.to_string_lossy());
    execute(runner, root, &[&cli_s, "--version"])?;
    execute(runner, root, &[&cli_s, "info", &design_s])?;
    execute(runner, root, &[&cli_s, "open", &design_s])?;
    let thumb_out = work.join("user-data/bracket-thumb.png");
    let (thumb_s, out_s) = (
        tools.thumbnailer.to_string_lossy(),
        thumb_out.to_string_lossy(),
    );
    execute(runner, root, &[&thumb_s, "--size", "64", &design_s, &out_s])?;
    verify_png_file(&thumb_out)
}

fn verify_png_file(path: &Path) -> BuildResult<()> {
    let bytes = fs::read(path).map_err(|err| {
        format!(
            "verify-upgrade thumbnail {}: expected rendered PNG: {err}",
            path.display()
        )
    })?;
    let valid =
        bytes.len() >= 16 && bytes[..8] == PNG_MAGIC && bytes[8..].windows(4).any(|w| w == b"IHDR");
    if !valid {
        return Err(format!(
            "verify-upgrade thumbnail {}: expected valid PNG signature and IHDR chunk",
            path.display()
        ));
    }
    Ok(())
}

pub(super) fn stage_real_candidate_binary(
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
) -> BuildResult<PathBuf> {
    let name = format!("{CLI_BINARY}{}", opts.platform.exe_suffix());
    let payload = opts.work_dir.join("staged-next").join(&name);
    let active = swap_paths(opts).active;
    copy_file(cli_bin, &payload)?;
    copy_file(cli_bin, &active)?;
    Ok(payload)
}

pub(super) fn build_and_verify_signed_manifest(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
    payload: &Path,
) -> BuildResult<SignedManifestBundle> {
    let channel = Channel::from_version(&opts.to_version);
    let manifest = construct_update_manifest(opts, channel, payload)?;
    let bundle = sign_ephemeral_manifest(opts, channel, &manifest)?;
    verify_manifest_policy_and_downgrade(opts, &bundle)?;
    verify_cli_update_check(root, runner, opts, cli_bin, &bundle)?;
    Ok(bundle)
}

fn construct_update_manifest(
    opts: &VerifyUpgradeOptions,
    channel: Channel,
    payload: &Path,
) -> BuildResult<UpdateManifest> {
    Ok(UpdateManifest {
        format: UPDATE_MANIFEST_FORMAT,
        channel,
        product_version: opts.to_version.clone(),
        published_at_unix: 1_796_700_000,
        application_commit: "a".repeat(40),
        minimum_from_version: Some(opts.from_version.clone()),
        api: sample_dep("Oblikovati/Oblikovati.API", "0.169.0", 'b'),
        kernel: sample_dep("Oblikovati/Martensite", "0.18.2", 'c'),
        release_notes_sha256: "d".repeat(64),
        artifacts: vec![standalone_artifact(opts.platform, payload)?],
    })
}

fn standalone_artifact(platform: UpgradePlatform, payload: &Path) -> BuildResult<UpdateArtifact> {
    let size_bytes = fs::metadata(payload).map_err(|e| e.to_string())?.len();
    let (arch, install_kind) = if platform == UpgradePlatform::Macos {
        ("universal", "app")
    } else {
        (std::env::consts::ARCH, "standalone")
    };
    Ok(UpdateArtifact {
        platform: platform.as_str().into(),
        arch: arch.into(),
        install_kind: install_kind.into(),
        url: "https://downloads.oblikovati.org/oblikovati".into(),
        size_bytes,
        sha256: sha256(payload)?,
        product_version: None,
    })
}

fn sample_dep(repository: &str, version: &str, ch: char) -> ReleasedDependency {
    ReleasedDependency {
        repository: repository.into(),
        version: version.into(),
        revision: ch.to_string().repeat(40),
    }
}

fn sign_ephemeral_manifest(
    opts: &VerifyUpgradeOptions,
    channel: Channel,
    manifest: &UpdateManifest,
) -> BuildResult<SignedManifestBundle> {
    let manifest_path = opts.work_dir.join("update-manifest.json");
    let sig_path = opts.work_dir.join("update-manifest.json.sig");
    let json = serde_json::to_string_pretty(manifest).map_err(|e| e.to_string())?;
    write_text(&manifest_path, &json)?;
    let seed = ephemeral_verify_seed(&opts.work_dir, &opts.from_version, &opts.to_version);
    sign_manifest_file(&manifest_path, &seed, &sig_path)?;
    Ok(SignedManifestBundle {
        manifest_path,
        sig_path,
        pubkey: public_key_hex(&seed)?,
        channel,
    })
}

fn verify_manifest_policy_and_downgrade(
    opts: &VerifyUpgradeOptions,
    bundle: &SignedManifestBundle,
) -> BuildResult<()> {
    let ok_policy = make_policy(bundle, &opts.from_version);
    verify_manifest_file(&bundle.manifest_path, &bundle.sig_path, &ok_policy)?;
    let newer = next_patch_version(&opts.to_version)?;
    let downgrade_policy = make_policy(bundle, &newer);
    if verify_manifest_file(&bundle.manifest_path, &bundle.sig_path, &downgrade_policy).is_ok() {
        return Err("verify-upgrade: anti-downgrade check unexpectedly accepted downgrade".into());
    }
    Ok(())
}

fn make_policy(bundle: &SignedManifestBundle, current: &str) -> VerificationPolicy {
    VerificationPolicy {
        expected_channel: bundle.channel,
        current_version: Some(current.to_owned()),
        min_published_at_unix: 1_796_600_000,
        keys: PinnedKeys {
            primary_hex: bundle.pubkey.clone(),
            secondary_hex: None,
        },
    }
}

fn verify_cli_update_check(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
    bundle: &SignedManifestBundle,
) -> BuildResult<()> {
    let args = cli_manifest_args(cli_bin, "check", bundle, &opts.from_version);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
}

fn cli_manifest_args(
    cli_bin: &Path,
    subcmd: &str,
    bundle: &SignedManifestBundle,
    from: &str,
) -> Vec<String> {
    let mut args = vec![
        cli_bin.to_string_lossy().into_owned(),
        "update".into(),
        subcmd.into(),
    ];
    args.extend(manifest_flag_pairs(bundle, from));
    args
}

fn manifest_flag_pairs(bundle: &SignedManifestBundle, from: &str) -> [String; 10] {
    [
        "--manifest-file".into(),
        bundle.manifest_path.to_string_lossy().into_owned(),
        "--sig-file".into(),
        bundle.sig_path.to_string_lossy().into_owned(),
        "--pubkey".into(),
        bundle.pubkey.clone(),
        "--channel".into(),
        bundle.channel.as_str().into(),
        "--current-version".into(),
        from.into(),
    ]
}

struct SwapPaths {
    active: PathBuf,
    staged: PathBuf,
    backup: PathBuf,
}

pub(super) fn verify_updater_download_swap_rollback(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli: &Path,
    payload: &Path,
    bundle: &SignedManifestBundle,
) -> BuildResult<()> {
    let paths = swap_paths(opts);
    run_cli_update_download(root, runner, opts, cli, payload, &paths.staged, bundle)?;
    verify_tampered_download_rejected(root, runner, opts, cli, bundle)?;
    let origin = standalone_updater_origin(opts);
    run_cli_update_apply(root, runner, opts, cli, origin, &paths)?;
    run_cli_update_rollback(root, runner, cli, origin, &paths.active, &paths.backup)
}

fn swap_paths(opts: &VerifyUpgradeOptions) -> SwapPaths {
    if opts.platform == UpgradePlatform::Macos {
        return SwapPaths {
            active: opts.work_dir.join("install/Oblikovati.app"),
            staged: opts.work_dir.join("install/Oblikovati.Staged.app"),
            backup: opts.work_dir.join("install/Oblikovati.Backup.app"),
        };
    }
    let ext = opts.platform.exe_suffix();
    SwapPaths {
        active: opts
            .work_dir
            .join("install/bin")
            .join(format!("{CLI_BINARY}{ext}")),
        staged: opts
            .work_dir
            .join("downloaded")
            .join(format!("{CLI_BINARY}-staged{ext}")),
        backup: opts
            .work_dir
            .join("install/bin")
            .join(format!("{CLI_BINARY}-backup{ext}")),
    }
}

fn standalone_updater_origin(opts: &VerifyUpgradeOptions) -> &'static str {
    match opts.platform {
        UpgradePlatform::Linux => "linux_standalone",
        UpgradePlatform::Windows => "windows_portable",
        UpgradePlatform::Macos => "macos_app",
    }
}

fn run_cli_update_download(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
    artifact: &Path,
    dest: &Path,
    bundle: &SignedManifestBundle,
) -> BuildResult<()> {
    let mut args = cli_manifest_args(cli_bin, "download", bundle, &opts.from_version);
    args.extend([
        "--platform".into(),
        opts.platform.as_str().into(),
        "--origin".into(),
        standalone_updater_origin(opts).into(),
        "--artifact-file".into(),
        artifact.to_string_lossy().into_owned(),
        "--dest-file".into(),
        dest.to_string_lossy().into_owned(),
    ]);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
}

fn verify_tampered_download_rejected(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
    bundle: &SignedManifestBundle,
) -> BuildResult<()> {
    let tampered = opts.work_dir.join("staged-tampered/oblikovati-cli");
    let dest = opts.work_dir.join("staged-tampered/out");
    write_text(&tampered, "CORRUPTED-PAYLOAD")?;
    if run_cli_update_download(root, runner, opts, cli_bin, &tampered, &dest, bundle).is_ok() {
        return Err("verify-upgrade: tampered artifact download unexpectedly succeeded".into());
    }
    Ok(())
}

fn run_cli_update_apply(
    root: &Path,
    runner: &dyn Runner,
    opts: &VerifyUpgradeOptions,
    cli_bin: &Path,
    origin: &str,
    paths: &SwapPaths,
) -> BuildResult<()> {
    let cli_s = cli_bin.to_string_lossy();
    execute(
        runner,
        root,
        &[&cli_s, "update", "status", "--json", "--origin", origin],
    )?;
    let swap_ver = detect_built_cli_version(root, runner, &cli_s, &opts.to_version);
    // Synthetic staged CLI swaps test manifest + SHA-256 + atomic rollback; real signed bundle
    // verification runs separately in `verify_upgrade_platform::verify_macos_signature`.
    let args = build_apply_args(&cli_s, origin, paths, &swap_ver, false);
    let refs: Vec<&str> = args.iter().map(String::as_str).collect();
    execute(runner, root, &refs)
}

fn detect_built_cli_version(root: &Path, runner: &dyn Runner, cli: &str, fallback: &str) -> String {
    let Ok(out) = runner.output(root, cli, &["--version"]) else {
        return fallback.to_owned();
    };
    out.split_whitespace()
        .nth(1)
        .filter(|tok| !tok.is_empty())
        .unwrap_or(fallback)
        .to_owned()
}

fn build_apply_args(
    cli: &str,
    origin: &str,
    paths: &SwapPaths,
    to_ver: &str,
    signed: bool,
) -> Vec<String> {
    let mut args = vec![cli.into(), "update".into(), "apply".into(), "--yes".into()];
    if !signed {
        args.push("--allow-unsigned".into());
    }
    for (flag, val) in [
        ("--origin", origin.to_owned()),
        ("--active", paths.active.to_string_lossy().into_owned()),
        ("--staged", paths.staged.to_string_lossy().into_owned()),
        ("--backup", paths.backup.to_string_lossy().into_owned()),
        ("--target-version", to_ver.to_owned()),
        ("--cli-verify", cli.to_owned()),
    ] {
        args.extend([flag.into(), val]);
    }
    args
}

fn run_cli_update_rollback(
    root: &Path,
    runner: &dyn Runner,
    cli_bin: &Path,
    origin: &str,
    active: &Path,
    backup: &Path,
) -> BuildResult<()> {
    let (cli_s, act_s, bak_s) = (
        cli_bin.to_string_lossy(),
        active.to_string_lossy(),
        backup.to_string_lossy(),
    );
    let args = [
        &*cli_s, "update", "rollback", "--origin", origin, "--active", &act_s, "--backup", &bak_s,
    ];
    execute(runner, root, &args)
}

pub(super) fn verify_post_upgrade_state(
    root: &Path,
    runner: &dyn Runner,
    cli_bin: &Path,
    design: &Path,
    work: &Path,
) -> BuildResult<()> {
    let (cli_s, des_s) = (cli_bin.to_string_lossy(), design.to_string_lossy());
    execute(runner, root, &[&cli_s, "info", &des_s])?;
    fs::remove_dir_all(work.join("install")).map_err(|e| e.to_string())?;
    let addin_text = read_text(&work.join("user-data/addins/sample-c-abi.yaml"))?;
    let addin_bin = work.join("user-data/addins/sample-c-abi.bin");
    if !design.is_file() || !addin_text.contains("abi: v1") || !addin_bin.is_file() {
        return Err("verify-upgrade: clean uninstall damaged user design or C-ABI add-in".into());
    }
    Ok(())
}

fn ephemeral_verify_seed(work_dir: &Path, from: &str, to: &str) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha256::new();
    hasher.update(work_dir.to_string_lossy().as_bytes());
    hasher.update(from.as_bytes());
    hasher.update(to.as_bytes());
    hasher.update(std::process::id().to_le_bytes());
    hasher.update(nanos.to_le_bytes());
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
