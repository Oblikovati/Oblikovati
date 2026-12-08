// SPDX-License-Identifier: GPL-2.0-only
//! Hermetic tests for `oblikovati-cli shell register|unregister|install-path` (`#4288`, `#4319`).

use oblikovati_cli::run;
use oblikovati_storage::NativePackageReader;
use std::ffi::OsString;
use tempfile::TempDir;

fn args(list: &[&str]) -> Vec<OsString> {
    list.iter().map(OsString::from).collect()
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
    assert!(mime.is_file());
    assert!(thumb.is_file());
    let thumb_text = std::fs::read_to_string(&thumb).unwrap();
    assert!(thumb_text.contains("oblikovati-thumbnailer --size %s %i %o"));

    run(
        &args(&["shell", "unregister", "--data-dir", &data.to_string_lossy()]),
        &mut reader,
        &mut out,
    )
    .unwrap();
    assert!(!mime.exists());
    assert!(!thumb.exists());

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
