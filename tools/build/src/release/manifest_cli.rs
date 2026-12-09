// SPDX-License-Identifier: GPL-2.0-only
//! CLI handlers for `cargo xtask release sign-manifest` and `verify-manifest`.

use crate::{
    channel::Channel,
    process::BuildResult,
    tree::read_text,
    update_manifest::{
        PinnedKeys, VerificationPolicy, public_key_hex, sign_manifest_file, verify_manifest_file,
    },
};
use std::path::{Path, PathBuf};

/// Dispatch `cargo xtask release sign-manifest <manifest> --key-file <file> --out <sig>`.
pub(crate) fn run_sign_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let (manifest, key_file, out) = parse_sign_args(root, args)?;
    let seed = read_text(&key_file)?;
    let pubkey = public_key_hex(seed.trim())?;
    sign_manifest_file(&manifest, seed.trim(), &out)?;
    println!(
        "Signed {} -> {} (pubkey: {pubkey})",
        manifest.display(),
        out.display()
    );
    Ok(())
}

/// Dispatch `cargo xtask release verify-manifest <manifest> --sig <sig> --pubkey <hex-or-file> ...`.
pub(crate) fn run_verify_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let (manifest, sig, policy) = parse_verify_args(root, args)?;
    let verified = verify_manifest_file(&manifest, &sig, &policy)?;
    let id = verified.channel.identity();
    println!(
        "Verified {} ({} {} / pkg={} / app_id={} / mac={} [{}] / msi={} / aur={} / cfg={} / title={})",
        manifest.display(),
        id.channel.as_str(),
        verified.product_version,
        id.package_name,
        id.desktop_id,
        id.macos_app_name,
        id.macos_bundle_id,
        id.windows_upgrade_code,
        id.aur_package,
        id.config_dir,
        id.display_name,
    );
    Ok(())
}

fn parse_sign_args(root: &Path, args: &[&str]) -> BuildResult<(PathBuf, PathBuf, PathBuf)> {
    let [manifest, rest @ ..] = args else {
        return Err("sign-manifest: expected <manifest> --key-file <path> --out <sig>".into());
    };
    let (mut key, mut out, mut idx) = (None, None, 0);
    while idx < rest.len() {
        let val = rest
            .get(idx + 1)
            .ok_or("sign-manifest: missing flag value")?;
        match rest[idx] {
            "--key-file" => key = Some(resolve(root, val)),
            "--out" => out = Some(resolve(root, val)),
            flag => return Err(format!("sign-manifest {flag:?}: unexpected flag")),
        }
        idx += 2;
    }
    let m_path = resolve(root, manifest);
    let out_path = out.unwrap_or_else(|| PathBuf::from(format!("{}.sig", m_path.display())));
    Ok((
        m_path,
        key.ok_or("sign-manifest: missing --key-file")?,
        out_path,
    ))
}

#[derive(Default)]
struct VerifyDraft {
    sig: Option<PathBuf>,
    primary: Option<String>,
    secondary: Option<String>,
    channel: Option<Channel>,
    current: Option<String>,
    min_unix: u64,
}

fn parse_verify_args(
    root: &Path,
    args: &[&str],
) -> BuildResult<(PathBuf, PathBuf, VerificationPolicy)> {
    let [manifest, rest @ ..] = args else {
        return Err(
            "verify-manifest: expected <manifest> --sig <path> --pubkey <hex|path> --channel <stable|nightly>"
                .into(),
        );
    };
    let mut draft = VerifyDraft::default();
    let mut idx = 0;
    while idx < rest.len() {
        idx = consume_verify_flag(root, rest, idx, &mut draft)?;
    }
    finalize_verify(resolve(root, manifest), draft)
}

fn consume_verify_flag(
    root: &Path,
    rest: &[&str],
    idx: usize,
    draft: &mut VerifyDraft,
) -> BuildResult<usize> {
    let val = rest
        .get(idx + 1)
        .ok_or("verify-manifest: missing flag value")?;
    match rest[idx] {
        "--sig" => draft.sig = Some(resolve(root, val)),
        "--pubkey" => draft.primary = Some(load_hex_or_file(root, val)?),
        "--secondary-pubkey" => draft.secondary = Some(load_hex_or_file(root, val)?),
        "--channel" => draft.channel = Some(Channel::parse(val)?),
        "--current-version" => draft.current = Some((*val).to_owned()),
        "--min-published-unix" => {
            draft.min_unix = val
                .parse()
                .map_err(|err| format!("--min-published-unix {val:?}: {err}"))?;
        }
        flag => return Err(format!("verify-manifest {flag:?}: unexpected flag")),
    }
    Ok(idx + 2)
}

fn finalize_verify(
    manifest: PathBuf,
    draft: VerifyDraft,
) -> BuildResult<(PathBuf, PathBuf, VerificationPolicy)> {
    let sig = draft
        .sig
        .unwrap_or_else(|| PathBuf::from(format!("{}.sig", manifest.display())));
    let policy = VerificationPolicy {
        expected_channel: draft.channel.ok_or("verify-manifest: missing --channel")?,
        current_version: draft.current,
        min_published_at_unix: draft.min_unix,
        keys: PinnedKeys {
            primary_hex: draft.primary.ok_or("verify-manifest: missing --pubkey")?,
            secondary_hex: draft.secondary,
        },
    };
    Ok((manifest, sig, policy))
}

fn load_hex_or_file(root: &Path, raw: &str) -> BuildResult<String> {
    let path = resolve(root, raw);
    if path.is_file() {
        return Ok(read_text(&path)?.trim().to_owned());
    }
    Ok(raw.trim().to_owned())
}

fn resolve(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}
