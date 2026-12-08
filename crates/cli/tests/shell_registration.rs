// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic tests for `oblikovati-cli shell register|unregister|install-path` (`#4288`, `#4319`).

use oblikovati_cli::{
    run,
    shell_windows::{
        SHELL_THUMB_HANDLER_GUID, THUMBNAIL_CLSID, register_windows_shell,
        unregister_windows_shell, windows_register_entries, windows_unregister_keys,
    },
    updater::{CommandExecutor, CommandOutput, UpdaterError},
};
use oblikovati_storage::NativePackageReader;
use std::{ffi::OsString, path::Path, sync::Mutex};
use tempfile::TempDir;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
}

#[derive(Default)]
struct FakeRegExecutor {
    calls: Mutex<Vec<String>>,
}

impl CommandExecutor for FakeRegExecutor {
    fn run(&self, program: &str, args: &[&str]) -> Result<CommandOutput, UpdaterError> {
        self.calls
            .lock()
            .unwrap()
            .push(format!("{program} {}", args.join(" ")));
        Ok(CommandOutput {
            status: 0,
            stdout: String::new(),
            stderr: String::new(),
        })
    }
}

#[test]
fn shell_register_unregister_and_install_path_operate_hermetically() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().join("xdg-data");
    let bin = dir.path().join("bin");
    let local_bin = dir.path().join("local-bin");
    let fake_cli = bin.join("oblikovati-cli");
    std::fs::create_dir_all(&bin).unwrap();
    std::fs::write(&fake_cli, b"cli").unwrap();

    let mut reader = NativePackageReader;
    let mut out = Vec::new();
    run(
        &args(&[
            "shell",
            "register",
            "--data-dir",
            &data.to_string_lossy(),
            "--bin-dir",
            &bin.to_string_lossy(),
        ]),
        &mut reader,
        &mut out,
    )
    .unwrap();
    let mime = data.join("mime/packages/org.oblikovati.xml");
    let thumb = data.join("thumbnailers/oblikovati.thumbnailer");
    let desktop = data.join("applications/org.oblikovati.Oblikovati.desktop");
    assert!(mime.is_file());
    assert!(thumb.is_file());
    assert!(desktop.is_file());

    let mime_text = std::fs::read_to_string(&mime).unwrap();
    for icon in [
        "application-x-oblikovati-part",
        "application-x-oblikovati-assembly",
        "application-x-oblikovati-drawing",
        "application-x-oblikovati-presentation",
        "application-x-oblikovati-ifeature",
        "application-x-oblikovati-legacy",
    ] {
        assert!(
            mime_text.contains(&format!("<icon name=\"{icon}\"/>")),
            "missing icon element for {icon}"
        );
    }
    assert!(mime_text.contains("<magic priority=\"60\">"));
    assert!(mime_text.contains("value=\"schemaVersion:\""));
    assert!(mime_text.contains("value=\"documentType: part\""));
    assert!(mime_text.contains("value=\"documentType: assembly\""));
    assert!(mime_text.contains("value=\"documentType: drawing\""));
    assert!(mime_text.contains("value=\"documentType: presentation\""));
    assert!(mime_text.contains("value=\"documentType: ifeature\""));

    let thumb_text = std::fs::read_to_string(&thumb).unwrap();
    assert!(thumb_text.contains("oblikovati-thumbnailer --size %s %i %o"));

    let desktop_text = std::fs::read_to_string(&desktop).unwrap();
    assert!(desktop_text.contains("[Desktop Entry]"));
    assert!(desktop_text.contains(&format!("Exec={} %F", bin.join("oblikovati").display())));
    assert!(desktop_text.contains("application/x-oblikovati-part;"));

    run(
        &args(&["shell", "unregister", "--data-dir", &data.to_string_lossy()]),
        &mut reader,
        &mut out,
    )
    .unwrap();
    assert!(!mime.exists());
    assert!(!thumb.exists());
    assert!(!desktop.exists());

    run(
        &args(&[
            "shell",
            "install-path",
            "--target-dir",
            &local_bin.to_string_lossy(),
            "--source",
            &fake_cli.to_string_lossy(),
        ]),
        &mut reader,
        &mut out,
    )
    .unwrap();
    let installed_cli = if cfg!(windows) {
        "oblikovati-cli.exe"
    } else {
        "oblikovati-cli"
    };
    assert!(local_bin.join(installed_cli).exists());

    assert!(run(&args(&["shell"]), &mut reader, &mut out).is_err());
    assert!(run(&args(&["shell", "unknown"]), &mut reader, &mut out).is_err());
}

#[test]
fn windows_shell_registry_registers_progids_shellex_and_clsid_and_unregisters() {
    let bin = Path::new(r"C:\Users\Engineer\AppData\Local\Programs\Oblikovati\bin");
    let entries = windows_register_entries(bin);
    assert!(entries.iter().any(|e| {
        e.key
            .ends_with(&format!(r"CLSID\{THUMBNAIL_CLSID}\InprocServer32"))
            && e.value_name.is_none()
            && e.data.contains("oblikovati_thumbnail_provider.dll")
    }));
    assert!(
        entries
            .iter()
            .any(|e| e.value_name.as_deref() == Some("ThreadingModel") && e.data == "Both")
    );
    for (ext, prog_id) in [
        ("opd", "Oblikovati.Part.1"),
        ("oad", "Oblikovati.Assembly.1"),
        ("odd", "Oblikovati.Drawing.1"),
        ("ord", "Oblikovati.Presentation.1"),
        ("oif", "Oblikovati.iFeature.1"),
        ("obk", "Oblikovati.Legacy.1"),
    ] {
        assert!(
            entries
                .iter()
                .any(|e| e.key == format!(r"HKCU\Software\Classes\.{ext}") && e.data == prog_id)
        );
        assert!(entries.iter().any(|e| {
            e.key == format!(r"HKCU\Software\Classes\.{ext}\ShellEx\{SHELL_THUMB_HANDLER_GUID}")
                && e.data == THUMBNAIL_CLSID
        }));
    }

    let exec = FakeRegExecutor::default();
    register_windows_shell(bin, &exec).unwrap();
    assert_eq!(exec.calls.lock().unwrap().len(), entries.len());

    let unreg_exec = FakeRegExecutor::default();
    unregister_windows_shell(&unreg_exec).unwrap();
    assert_eq!(
        unreg_exec.calls.lock().unwrap().len(),
        windows_unregister_keys().len()
    );
}
