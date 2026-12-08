// SPDX-License-Identifier: GPL-2.0-only
//! Windows `HKCU\Software\Classes` ProgID, ShellEx thumbnail handler, and COM CLSID registration (`#4319`).

use oblikovati_updater::CommandExecutor;
use std::path::Path;

/// Stable COM CLSID for `oblikovati_thumbnail_provider.dll` (`ADR-0049`).
pub const THUMBNAIL_CLSID: &str = "{B7E2D4C1-4A9F-4C6B-9E12-8F3A2C5D6E01}";

/// Windows Explorer `IThumbnailProvider` ShellEx GUID.
pub const SHELL_THUMB_HANDLER_GUID: &str = "{e357fccd-a995-4576-b01f-234630154e96}";

const DOC_TYPES: [(&str, &str, &str); 6] = [
    ("opd", "Oblikovati.Part.1", "Oblikovati Part Document"),
    (
        "oad",
        "Oblikovati.Assembly.1",
        "Oblikovati Assembly Document",
    ),
    ("odd", "Oblikovati.Drawing.1", "Oblikovati Drawing Document"),
    (
        "ord",
        "Oblikovati.Presentation.1",
        "Oblikovati Presentation Document",
    ),
    (
        "oif",
        "Oblikovati.iFeature.1",
        "Oblikovati iFeature Document",
    ),
    ("obk", "Oblikovati.Legacy.1", "Oblikovati Legacy Package"),
];

/// One `HKCU\Software\Classes` registry value write operation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistryEntry {
    pub key: String,
    pub value_name: Option<String>,
    pub data: String,
}

/// Build the complete list of `HKCU\Software\Classes` entries for ProgIDs, ShellEx, and CLSID.
pub fn windows_register_entries(bin_dir: &Path) -> Vec<RegistryEntry> {
    let exe = bin_dir.join("oblikovati.exe");
    let dll = bin_dir.join("oblikovati_thumbnail_provider.dll");
    let mut entries = clsid_entries(&dll);
    for (ext, prog_id, label) in DOC_TYPES {
        push_doc_entries(&mut entries, ext, prog_id, label, &exe);
    }
    entries
}

/// Build the list of `HKCU\Software\Classes` registry keys deleted on shell unregister.
pub fn windows_unregister_keys() -> Vec<String> {
    let mut keys = vec![format!(r"HKCU\Software\Classes\CLSID\{THUMBNAIL_CLSID}")];
    for (ext, prog_id, _) in DOC_TYPES {
        keys.push(format!(r"HKCU\Software\Classes\.{ext}"));
        keys.push(format!(r"HKCU\Software\Classes\{prog_id}"));
    }
    keys
}

/// Apply Windows per-user `HKCU\Software\Classes` registration via `reg.exe` + `SHChangeNotify`.
pub fn register_windows_shell(bin_dir: &Path, cmd: &dyn CommandExecutor) -> Result<(), String> {
    for entry in windows_register_entries(bin_dir) {
        apply_reg_add(&entry, cmd)?;
    }
    notify_shell_change();
    Ok(())
}

/// Remove Windows per-user `HKCU\Software\Classes` registration via `reg.exe` + `SHChangeNotify`.
pub fn unregister_windows_shell(cmd: &dyn CommandExecutor) -> Result<(), String> {
    for key in windows_unregister_keys() {
        let _ = cmd.run("reg", &["delete", &key, "/f"]);
    }
    notify_shell_change();
    Ok(())
}

fn clsid_entries(dll: &Path) -> Vec<RegistryEntry> {
    let clsid_root = format!(r"HKCU\Software\Classes\CLSID\{THUMBNAIL_CLSID}");
    let inproc = format!(r"{clsid_root}\InprocServer32");
    vec![
        reg_default(clsid_root, "Oblikovati Thumbnail Provider"),
        reg_default(inproc.clone(), dll.to_string_lossy().into_owned()),
        RegistryEntry {
            key: inproc,
            value_name: Some("ThreadingModel".into()),
            data: "Both".into(),
        },
    ]
}

fn push_doc_entries(
    out: &mut Vec<RegistryEntry>,
    ext: &str,
    prog_id: &str,
    label: &str,
    exe: &Path,
) {
    let ext_key = format!(r"HKCU\Software\Classes\.{ext}");
    let shellex = format!(r"{ext_key}\ShellEx\{SHELL_THUMB_HANDLER_GUID}");
    let prog_key = format!(r"HKCU\Software\Classes\{prog_id}");
    let open_cmd = format!(r"{prog_key}\shell\open\command");
    out.push(reg_default(ext_key, prog_id));
    out.push(reg_default(shellex, THUMBNAIL_CLSID));
    out.push(reg_default(prog_key, label));
    out.push(reg_default(
        open_cmd,
        format!("\"{}\" \"%1\"", exe.display()),
    ));
}

fn reg_default(key: String, data: impl Into<String>) -> RegistryEntry {
    RegistryEntry {
        key,
        value_name: None,
        data: data.into(),
    }
}

fn apply_reg_add(entry: &RegistryEntry, cmd: &dyn CommandExecutor) -> Result<(), String> {
    let out = match &entry.value_name {
        Some(name) => cmd.run(
            "reg",
            &[
                "add",
                &entry.key,
                "/v",
                name,
                "/t",
                "REG_SZ",
                "/d",
                &entry.data,
                "/f",
            ],
        ),
        None => cmd.run(
            "reg",
            &[
                "add",
                &entry.key,
                "/ve",
                "/t",
                "REG_SZ",
                "/d",
                &entry.data,
                "/f",
            ],
        ),
    }
    .map_err(|e| e.to_string())?;
    if out.status != 0 {
        return Err(format!(
            "reg add {} failed: {}",
            entry.key,
            out.stderr.trim()
        ));
    }
    Ok(())
}

fn notify_shell_change() {
    #[cfg(windows)]
    crate::shell_win32::notify_explorer_assoc_changed();
}
