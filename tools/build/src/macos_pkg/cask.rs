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

fn parse_cask_args(root: &Path, args: &[&str]) -> BuildResult<CaskOptions> {
    let (mut version, mut dmg, mut out, mut url_base, mut channel) =
        (None, None, None, None, None::<Channel>);
    let mut i = 0;
    while i < args.len() {
        match args[i] {
            "--version" => {
                i += 1;
                version = Some(take_arg(args, i, "--version")?.to_owned());
            }
            "--dmg" => {
                i += 1;
                dmg = Some(resolve(root, take_arg(args, i, "--dmg")?));
            }
            "--out" => {
                i += 1;
                out = Some(resolve(root, take_arg(args, i, "--out")?));
            }
            "--url-base" => {
                i += 1;
                url_base = Some(take_arg(args, i, "--url-base")?.to_owned());
            }
            "--channel" => {
                i += 1;
                channel = Some(Channel::parse(take_arg(args, i, "--channel")?)?);
            }
            other => return Err(format!("homebrew-cask: unexpected argument {other:?}")),
        }
        i += 1;
    }
    build_cask_options(version, dmg, out, url_base, channel)
}

fn build_cask_options(
    version: Option<String>,
    dmg: Option<PathBuf>,
    out: Option<PathBuf>,
    url_base: Option<String>,
    channel: Option<Channel>,
) -> BuildResult<CaskOptions> {
    let version = version.ok_or("homebrew-cask: missing --version <version>")?;
    validate_version(&version)?;
    let dmg_path = dmg.ok_or("homebrew-cask: missing --dmg <path>")?;
    let output_dir = out.ok_or("homebrew-cask: missing --out <dir>")?;
    let channel = channel.unwrap_or_else(|| Channel::from_version(&version));
    let url_base = url_base.unwrap_or_else(|| format!("{DEFAULT_URL_BASE}/rust-v{version}"));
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

/// Render a deterministic Homebrew Cask Ruby definition.
pub(crate) fn render_cask(opts: &CaskOptions, digest: &str) -> String {
    let id = opts.channel.identity();
    let dmg_name = opts
        .dmg_path
        .file_name()
        .and_then(|n| n.to_str())
        .map(str::to_owned)
        .unwrap_or_else(|| dmg_filename(&opts.version));
    let url = format!("{}/{dmg_name}", opts.url_base.trim_end_matches('/'));
    format!(
        "cask \"{token}\" do\n\
  version \"{version}\"\n\
  sha256 \"{digest}\"\n\
\n\
  url \"{url}\"\n\
  name \"{display}\"\n\
  desc \"Parametric, feature-based mechanical CAD application\"\n\
  homepage \"https://github.com/Oblikovati/Oblikovati\"\n\
\n\
  depends_on macos: \">= :big_sur\"\n\
\n\
  app \"{app_name}\"\n\
  binary \"#{{appdir}}/{app_name}/Contents/MacOS/oblikovati-cli\"\n\
\n\
  zap trash: [\n\
    \"~/Library/Application Support/{config_dir}\",\n\
    \"~/Library/Caches/{bundle_id}\",\n\
    \"~/Library/Preferences/{bundle_id}.plist\",\n\
  ]\n\
end\n",
        token = id.package_name,
        version = opts.version,
        display = id.display_name,
        app_name = id.macos_app_name,
        config_dir = id.config_dir,
        bundle_id = id.macos_bundle_id,
    )
}

/// Deterministic structural lint for generated Homebrew Cask Ruby files.
pub(crate) fn lint_cask(content: &str) -> BuildResult<()> {
    let required = [
        "cask \"",
        "version \"",
        "sha256 \"",
        "url \"https://",
        "app \"",
        "binary \"#{appdir}/",
        "zap trash: [",
    ];
    for needle in required {
        if !content.contains(needle) {
            return Err(format!(
                "homebrew-cask lint: missing required stanza {needle:?}"
            ));
        }
    }
    let trimmed = content.trim();
    if !trimmed.starts_with("cask \"") || !trimmed.ends_with("end") {
        return Err("homebrew-cask lint: expected top-level `cask ... do ... end` block".into());
    }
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
