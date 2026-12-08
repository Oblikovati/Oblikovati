// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic Homebrew Cask generator & linter (`cargo xtask release homebrew-cask`, #4319).

use crate::{
    channel::Channel, distribution::sha256, macos_pkg::dmg_filename, platform::validate_version,
    process::BuildResult, tree::write_text,
};
use std::path::{Path, PathBuf};

const DEFAULT_URL_BASE: &str = "https://github.com/Oblikovati/Oblikovati/releases/download";

/// Options for generating a Homebrew Cask definition (`Casks/oblikovati.rb`).
#[derive(Clone, Debug)]
pub(crate) struct CaskOptions {
    pub(crate) version: String,
    pub(crate) channel: Channel,
    pub(crate) dmg_path: PathBuf,
    pub(crate) output_dir: PathBuf,
    pub(crate) url_base: String,
}

/// CLI entrypoint for `cargo xtask release homebrew-cask`.
pub(crate) fn run_cask_cli(root: &Path, args: &[&str]) -> BuildResult<()> {
    let opts = parse_cask_args(root, args)?;
    let path = generate_cask(&opts)?;
    println!("homebrew-cask: wrote {}", path.display());
    Ok(())
}

#[derive(Default)]
struct CaskDraft {
    version: Option<String>,
    dmg: Option<PathBuf>,
    out: Option<PathBuf>,
    url_base: Option<String>,
    channel: Option<Channel>,
}

fn parse_cask_args(root: &Path, args: &[&str]) -> BuildResult<CaskOptions> {
    let (mut draft, mut idx) = (CaskDraft::default(), 0);
    while idx < args.len() {
        let val = take_arg(args, idx + 1, args[idx])?;
        apply_cask_flag(root, args[idx], val, &mut draft)?;
        idx += 2;
    }
    build_cask_options(draft)
}

fn apply_cask_flag(root: &Path, flag: &str, val: &str, draft: &mut CaskDraft) -> BuildResult<()> {
    match flag {
        "--version" => draft.version = Some(val.to_owned()),
        "--dmg" => draft.dmg = Some(resolve(root, val)),
        "--out" => draft.out = Some(resolve(root, val)),
        "--url-base" => draft.url_base = Some(val.to_owned()),
        "--channel" => draft.channel = Some(Channel::parse(val)?),
        other => return Err(format!("homebrew-cask: unexpected argument {other:?}")),
    }
    Ok(())
}

fn build_cask_options(draft: CaskDraft) -> BuildResult<CaskOptions> {
    let version = draft
        .version
        .ok_or("homebrew-cask: missing --version <version>")?;
    validate_version(&version)?;
    let dmg_path = draft.dmg.ok_or("homebrew-cask: missing --dmg <path>")?;
    let output_dir = draft.out.ok_or("homebrew-cask: missing --out <dir>")?;
    let channel = draft
        .channel
        .unwrap_or_else(|| Channel::from_version(&version));
    let url_base = draft
        .url_base
        .unwrap_or_else(|| format!("{DEFAULT_URL_BASE}/rust-v{version}"));
    Ok(CaskOptions {
        version,
        channel,
        dmg_path,
        output_dir,
        url_base,
    })
}

fn take_arg<'a>(args: &'a [&str], idx: usize, flag: &str) -> BuildResult<&'a str> {
    args.get(idx)
        .copied()
        .ok_or_else(|| format!("homebrew-cask: missing value for {flag}"))
}

fn resolve(root: &Path, raw: &str) -> PathBuf {
    let p = Path::new(raw);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    }
}

/// Compute SHA-256 of the universal `.dmg`, render, lint, and write `Casks/<token>.rb`.
pub(crate) fn generate_cask(opts: &CaskOptions) -> BuildResult<PathBuf> {
    let digest = sha256(&opts.dmg_path)?;
    let content = render_cask(opts, &digest);
    lint_cask(&content)?;
    let token = opts.channel.identity().package_name;
    let out_path = opts.output_dir.join("Casks").join(format!("{token}.rb"));
    write_text(&out_path, &content)?;
    Ok(out_path)
}

const CASK_TEMPLATE: &str = "\
cask \"{token}\" do
  version \"{version}\"
  sha256 \"{digest}\"

  url \"{url}\"
  name \"{display}\"
  desc \"Parametric, feature-based mechanical CAD application\"
  homepage \"https://github.com/Oblikovati/Oblikovati\"

  depends_on macos: \">= :big_sur\"

  app \"{app_name}\"
  binary \"#{appdir}/{app_name}/Contents/MacOS/oblikovati-cli\"

  zap trash: [
    \"~/Library/Application Support/{config_dir}\",
    \"~/Library/Caches/{bundle_id}\",
    \"~/Library/Preferences/{bundle_id}.plist\",
  ]
end
";

/// Render a deterministic Homebrew Cask Ruby definition.
pub(crate) fn render_cask(opts: &CaskOptions, digest: &str) -> String {
    let id = opts.channel.identity();
    let dmg_name = opts
        .dmg_path
        .file_name()
        .and_then(|n| n.to_str())
        .map_or_else(|| dmg_filename(&opts.version), str::to_owned);
    let url = format!("{}/{dmg_name}", opts.url_base.trim_end_matches('/'));
    CASK_TEMPLATE
        .replace("{token}", id.package_name)
        .replace("{version}", &opts.version)
        .replace("{digest}", digest)
        .replace("{url}", &url)
        .replace("{display}", id.display_name)
        .replace("{app_name}", id.macos_app_name)
        .replace("{config_dir}", id.config_dir)
        .replace("{bundle_id}", id.macos_bundle_id)
}

/// Deterministic structural lint for generated Homebrew Cask Ruby files.
pub(crate) fn lint_cask(content: &str) -> BuildResult<()> {
    check_required_cask_stanzas(content)?;
    let trimmed = content.trim();
    if !trimmed.starts_with("cask \"") || !trimmed.ends_with("end") {
        return Err("homebrew-cask lint: expected top-level `cask ... do ... end` block".into());
    }
    lint_cask_sha256(content)
}

fn check_required_cask_stanzas(content: &str) -> BuildResult<()> {
    const REQUIRED: [&str; 7] = [
        "cask \"",
        "version \"",
        "sha256 \"",
        "url \"https://",
        "app \"",
        "binary \"#{appdir}/",
        "zap trash: [",
    ];
    for needle in REQUIRED {
        if !content.contains(needle) {
            return Err(format!(
                "homebrew-cask lint: missing required stanza {needle:?}"
            ));
        }
    }
    Ok(())
}

fn lint_cask_sha256(content: &str) -> BuildResult<()> {
    let sha_line = content
        .lines()
        .find(|line| line.trim_start().starts_with("sha256 \""))
        .ok_or("homebrew-cask lint: missing sha256 line")?;
    let hex = sha_line
        .split('"')
        .nth(1)
        .ok_or("homebrew-cask lint: malformed sha256 line")?;
    if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("homebrew-cask lint: invalid sha256 {hex:?}"));
    }
    Ok(())
}
