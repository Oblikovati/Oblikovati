// SPDX-License-Identifier: GPL-2.0-only
//! User-level OS shell, MIME, thumbnailer, and CLI PATH registration (`#4288`, `#4319`).

use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const MIME_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-oblikovati-part"><comment>Oblikovati Part</comment><sub-class-of type="application/yaml"/><glob pattern="*.opd"/></mime-type>
  <mime-type type="application/x-oblikovati-assembly"><comment>Oblikovati Assembly</comment><sub-class-of type="application/yaml"/><glob pattern="*.oad"/></mime-type>
  <mime-type type="application/x-oblikovati-drawing"><comment>Oblikovati Drawing</comment><sub-class-of type="application/yaml"/><glob pattern="*.odd"/></mime-type>
  <mime-type type="application/x-oblikovati-presentation"><comment>Oblikovati Presentation</comment><sub-class-of type="application/yaml"/><glob pattern="*.ord"/></mime-type>
  <mime-type type="application/x-oblikovati-ifeature"><comment>Oblikovati iFeature</comment><sub-class-of type="application/yaml"/><glob pattern="*.oif"/></mime-type>
  <mime-type type="application/x-oblikovati-legacy"><comment>Oblikovati Legacy Package</comment><sub-class-of type="application/yaml"/><glob pattern="*.obk"/></mime-type>
</mime-info>
"#;

const MIME_TYPES: &str = "application/x-oblikovati-part;application/x-oblikovati-assembly;application/x-oblikovati-drawing;application/x-oblikovati-presentation;application/x-oblikovati-ifeature;application/x-oblikovati-legacy;";

/// Dispatch `oblikovati-cli shell <register|unregister|install-path> [...]`.
pub(crate) fn run(operands: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let Some((action, rest)) = operands.split_first() else {
        return Err("shell: expected register, unregister, or install-path".into());
    };
    match action.to_str() {
        Some("register") => register_user_shell(rest, output),
        Some("unregister") => unregister_user_shell(rest, output),
        Some("install-path") => install_cli_path(rest, output),
        _ => Err(format!(
            "shell {action:?}: expected register, unregister, or install-path"
        )),
    }
}

fn register_user_shell(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let (data_dir, bin_dir) = parse_shell_dirs(args)?;
    let thumb_bin = bin_dir.join("oblikovati-thumbnailer");
    let mime_dir = data_dir.join("mime/packages");
    let thumb_dir = data_dir.join("thumbnailers");
    fs::create_dir_all(&mime_dir).map_err(|e| format!("{}: {e}", mime_dir.display()))?;
    fs::create_dir_all(&thumb_dir).map_err(|e| format!("{}: {e}", thumb_dir.display()))?;
    let mime_file = mime_dir.join("org.oblikovati.xml");
    let thumb_file = thumb_dir.join("oblikovati.thumbnailer");
    fs::write(&mime_file, MIME_XML).map_err(|e| format!("{}: {e}", mime_file.display()))?;
    let entry = format!(
        "[Thumbnailer Entry]\nTryExec={0}\nExec={0} --size %s %i %o\nMimeType={MIME_TYPES}\n",
        thumb_bin.display()
    );
    fs::write(&thumb_file, entry).map_err(|e| format!("{}: {e}", thumb_file.display()))?;
    try_update_mime_db(&data_dir.join("mime"));
    writeln!(
        output,
        "Registered Oblikovati MIME and thumbnailer descriptors in {}",
        data_dir.display()
    )
    .map_err(|e| e.to_string())
}

fn unregister_user_shell(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let (data_dir, _) = parse_shell_dirs(args)?;
    for rel in [
        "mime/packages/org.oblikovati.xml",
        "thumbnailers/oblikovati.thumbnailer",
    ] {
        let path = data_dir.join(rel);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    try_update_mime_db(&data_dir.join("mime"));
    writeln!(
        output,
        "Unregistered Oblikovati user shell descriptors from {}",
        data_dir.display()
    )
    .map_err(|e| e.to_string())
}

fn install_cli_path(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let (target_dir, source_exe) = parse_install_path_args(args)?;
    fs::create_dir_all(&target_dir).map_err(|e| format!("{}: {e}", target_dir.display()))?;
    let link_name = if cfg!(windows) {
        "oblikovati-cli.exe"
    } else {
        "oblikovati-cli"
    };
    let dest = target_dir.join(link_name);
    if dest.exists() || dest.symlink_metadata().is_ok() {
        fs::remove_file(&dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    }
    link_or_copy(&source_exe, &dest)?;
    writeln!(
        output,
        "Installed oblikovati-cli helper at {} -> {}",
        dest.display(),
        source_exe.display()
    )
    .map_err(|e| e.to_string())
}

fn parse_shell_dirs(args: &[OsString]) -> Result<(PathBuf, PathBuf), String> {
    let (mut data_dir, mut bin_dir, mut idx) = (None, None, 0);
    while idx < args.len() {
        let val = args.get(idx + 1).ok_or("shell: missing flag value")?;
        match args[idx].to_str() {
            Some("--data-dir") => data_dir = Some(PathBuf::from(val)),
            Some("--bin-dir") => bin_dir = Some(PathBuf::from(val)),
            other => return Err(format!("shell {other:?}: unexpected flag")),
        }
        idx += 2;
    }
    let resolved_data = match data_dir {
        Some(dir) => dir,
        None => default_xdg_data_dir()?,
    };
    let resolved_bin = match bin_dir {
        Some(dir) => dir,
        None => default_bin_dir(),
    };
    Ok((resolved_data, resolved_bin))
}

fn parse_install_path_args(args: &[OsString]) -> Result<(PathBuf, PathBuf), String> {
    let (mut target_dir, mut source_exe, mut idx) = (None, None, 0);
    while idx < args.len() {
        let val = args
            .get(idx + 1)
            .ok_or("shell install-path: missing value")?;
        match args[idx].to_str() {
            Some("--target-dir") => target_dir = Some(PathBuf::from(val)),
            Some("--source") => source_exe = Some(PathBuf::from(val)),
            other => return Err(format!("shell install-path {other:?}: unexpected flag")),
        }
        idx += 2;
    }
    let target = match target_dir {
        Some(dir) => dir,
        None => default_local_bin_dir()?,
    };
    let source = match source_exe {
        Some(src) => src,
        None => std::env::current_exe().map_err(|e| format!("current_exe: {e}"))?,
    };
    Ok((target, source))
}

fn default_xdg_data_dir() -> Result<PathBuf, String> {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
        && !xdg.is_empty()
    {
        return Ok(PathBuf::from(xdg));
    }
    let home = std::env::var("HOME").map_err(|_| "HOME: not set; pass --data-dir".to_string())?;
    Ok(PathBuf::from(home).join(".local/share"))
}

fn default_local_bin_dir() -> Result<PathBuf, String> {
    let home = std::env::var("HOME").map_err(|_| "HOME: not set; pass --target-dir".to_string())?;
    Ok(PathBuf::from(home).join(".local/bin"))
}

fn default_bin_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("/usr/bin"))
}

fn try_update_mime_db(mime_dir: &Path) {
    if mime_dir.is_dir() {
        let _ = Command::new("update-mime-database").arg(mime_dir).status();
    }
}

#[cfg(unix)]
fn link_or_copy(source: &Path, dest: &Path) -> Result<(), String> {
    std::os::unix::fs::symlink(source, dest)
        .map_err(|e| format!("symlink {} -> {}: {e}", dest.display(), source.display()))
}

#[cfg(not(unix))]
fn link_or_copy(source: &Path, dest: &Path) -> Result<(), String> {
    fs::copy(source, dest)
        .map(|_| ())
        .map_err(|e| format!("copy {} -> {}: {e}", source.display(), dest.display()))
}
