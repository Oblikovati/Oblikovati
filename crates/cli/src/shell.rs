// SPDX-License-Identifier: GPL-2.0-only
//! User-level OS shell, MIME, `.desktop`, thumbnailer, Windows registry, and CLI PATH registration (`#4288`, `#4319`).

use std::{
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};

const MIME_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-oblikovati-part">
    <comment>Oblikovati Part Document</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-part"/>
    <glob pattern="*.opd"/>
    <magic priority="60">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType: part"/>
      </match>
    </magic>
  </mime-type>
  <mime-type type="application/x-oblikovati-assembly">
    <comment>Oblikovati Assembly Document</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-assembly"/>
    <glob pattern="*.oad"/>
    <magic priority="60">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType: assembly"/>
      </match>
    </magic>
  </mime-type>
  <mime-type type="application/x-oblikovati-drawing">
    <comment>Oblikovati Drawing Document</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-drawing"/>
    <glob pattern="*.odd"/>
    <magic priority="60">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType: drawing"/>
      </match>
    </magic>
  </mime-type>
  <mime-type type="application/x-oblikovati-presentation">
    <comment>Oblikovati Presentation Document</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-presentation"/>
    <glob pattern="*.ord"/>
    <magic priority="60">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType: presentation"/>
      </match>
    </magic>
  </mime-type>
  <mime-type type="application/x-oblikovati-ifeature">
    <comment>Oblikovati iFeature Document</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-ifeature"/>
    <glob pattern="*.oif"/>
    <magic priority="60">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType: ifeature"/>
      </match>
    </magic>
  </mime-type>
  <mime-type type="application/x-oblikovati-legacy">
    <comment>Oblikovati Legacy Package</comment>
    <sub-class-of type="application/yaml"/>
    <icon name="application-x-oblikovati-legacy"/>
    <glob pattern="*.obk"/>
    <magic priority="55">
      <match type="string" offset="0:64" value="schemaVersion:">
        <match type="string" offset="0:256" value="documentType:"/>
      </match>
    </magic>
  </mime-type>
</mime-info>
"#;

const MIME_TYPES: &str = "application/x-oblikovati-part;application/x-oblikovati-assembly;application/x-oblikovati-drawing;application/x-oblikovati-presentation;application/x-oblikovati-ifeature;application/x-oblikovati-legacy;";

const REGISTERED_FILES: [&str; 3] = [
    "mime/packages/org.oblikovati.xml",
    "thumbnailers/oblikovati.thumbnailer",
    "applications/org.oblikovati.Oblikovati.desktop",
];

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
    let (explicit_data, bin_dir) = parse_shell_flags(args)?;
    #[cfg(windows)]
    if explicit_data.is_none() {
        return register_windows_only(&bin_dir, output);
    }
    let data_dir = resolve_xdg_data_dir(explicit_data)?;
    write_xdg_descriptors(&data_dir, &bin_dir)?;
    #[cfg(windows)]
    crate::shell_windows::register_windows_shell(&bin_dir, &oblikovati_updater::OsCommandExecutor)?;
    writeln!(
        output,
        "Registered Oblikovati MIME, desktop, and thumbnailer descriptors in {}",
        data_dir.display()
    )
    .map_err(|e| e.to_string())
}

#[cfg(windows)]
fn register_windows_only(bin_dir: &Path, output: &mut dyn Write) -> Result<(), String> {
    crate::shell_windows::register_windows_shell(bin_dir, &oblikovati_updater::OsCommandExecutor)?;
    writeln!(
        output,
        "Registered Oblikovati Windows shell entries for {}",
        bin_dir.display()
    )
    .map_err(|e| e.to_string())
}

fn write_xdg_descriptors(data_dir: &Path, bin_dir: &Path) -> Result<(), String> {
    let mime_dir = data_dir.join("mime/packages");
    let thumb_dir = data_dir.join("thumbnailers");
    let apps_dir = data_dir.join("applications");
    for dir in [&mime_dir, &thumb_dir, &apps_dir] {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    write_text(&mime_dir.join("org.oblikovati.xml"), MIME_XML)?;
    write_text(
        &thumb_dir.join("oblikovati.thumbnailer"),
        &render_thumbnailer_entry(bin_dir),
    )?;
    write_text(
        &apps_dir.join("org.oblikovati.Oblikovati.desktop"),
        &render_desktop_entry(bin_dir),
    )?;
    try_refresh_xdg_databases(data_dir);
    Ok(())
}

fn render_thumbnailer_entry(bin_dir: &Path) -> String {
    let thumb_bin = bin_dir.join("oblikovati-thumbnailer");
    format!(
        "[Thumbnailer Entry]\nTryExec={0}\nExec={0} --size %s %i %o\nMimeType={MIME_TYPES}\n",
        thumb_bin.display()
    )
}

fn render_desktop_entry(bin_dir: &Path) -> String {
    let app_bin = bin_dir.join("oblikovati");
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.5\n\
         Name=Oblikovati\n\
         GenericName=Parametric Mechanical CAD\n\
         Comment=Parametric, feature-based mechanical CAD application\n\
         Exec={} %F\n\
         Icon=oblikovati\n\
         Terminal=false\n\
         Categories=Graphics;3DGraphics;Engineering;\n\
         Keywords=CAD;3D;Mechanical;Parametric;Part;Assembly;Drawing;\n\
         MimeType={MIME_TYPES}\n\
         StartupNotify=true\n\
         StartupWMClass=oblikovati\n",
        app_bin.display()
    )
}

fn write_text(path: &Path, contents: &str) -> Result<(), String> {
    fs::write(path, contents).map_err(|e| format!("{}: {e}", path.display()))
}

fn unregister_user_shell(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let (explicit_data, _) = parse_shell_flags(args)?;
    #[cfg(windows)]
    if explicit_data.is_none() {
        crate::shell_windows::unregister_windows_shell(&oblikovati_updater::OsCommandExecutor)?;
        return writeln!(output, "Unregistered Oblikovati Windows shell entries")
            .map_err(|e| e.to_string());
    }
    let data_dir = resolve_xdg_data_dir(explicit_data)?;
    remove_xdg_descriptors(&data_dir)?;
    #[cfg(windows)]
    crate::shell_windows::unregister_windows_shell(&oblikovati_updater::OsCommandExecutor)?;
    writeln!(
        output,
        "Unregistered Oblikovati user shell descriptors from {}",
        data_dir.display()
    )
    .map_err(|e| e.to_string())
}

fn remove_xdg_descriptors(data_dir: &Path) -> Result<(), String> {
    for rel in REGISTERED_FILES {
        let path = data_dir.join(rel);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    try_refresh_xdg_databases(data_dir);
    Ok(())
}

fn install_cli_path(args: &[OsString], output: &mut dyn Write) -> Result<(), String> {
    let (target_dir, source_exe) = parse_install_path_args(args)?;
    fs::create_dir_all(&target_dir).map_err(|e| format!("{}: {e}", target_dir.display()))?;
    let dest = target_dir.join(cli_link_name());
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

fn cli_link_name() -> &'static str {
    if cfg!(windows) {
        "oblikovati-cli.exe"
    } else {
        "oblikovati-cli"
    }
}

fn parse_shell_flags(args: &[OsString]) -> Result<(Option<PathBuf>, PathBuf), String> {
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
    Ok((data_dir, bin_dir.unwrap_or_else(default_bin_dir)))
}

fn resolve_xdg_data_dir(explicit: Option<PathBuf>) -> Result<PathBuf, String> {
    match explicit {
        Some(dir) => Ok(dir),
        None => default_xdg_data_dir(),
    }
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
    resolve_install_paths(target_dir, source_exe)
}

fn resolve_install_paths(
    target_dir: Option<PathBuf>,
    source_exe: Option<PathBuf>,
) -> Result<(PathBuf, PathBuf), String> {
    let target = target_dir.map_or_else(default_local_bin_dir, Ok)?;
    let source = source_exe.map_or_else(
        || std::env::current_exe().map_err(|e| format!("current_exe: {e}")),
        Ok,
    )?;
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
    if let Ok(home) = std::env::var("HOME")
        && !home.is_empty()
    {
        return Ok(PathBuf::from(home).join(".local/bin"));
    }
    if let Ok(local_app_data) = std::env::var("LOCALAPPDATA")
        && !local_app_data.is_empty()
    {
        return Ok(PathBuf::from(local_app_data).join("Programs/Oblikovati/bin"));
    }
    if let Ok(profile) = std::env::var("USERPROFILE")
        && !profile.is_empty()
    {
        return Ok(PathBuf::from(profile).join(".local/bin"));
    }
    Err("HOME/LOCALAPPDATA/USERPROFILE: not set; pass --target-dir".to_string())
}

fn default_bin_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("/usr/bin"))
}

fn try_refresh_xdg_databases(data_dir: &Path) {
    let mime_dir = data_dir.join("mime");
    if mime_dir.is_dir() {
        let _ = Command::new("update-mime-database").arg(&mime_dir).status();
    }
    let apps_dir = data_dir.join("applications");
    if apps_dir.is_dir() {
        let _ = Command::new("update-desktop-database")
            .arg(&apps_dir)
            .status();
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
