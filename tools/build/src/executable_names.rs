// SPDX-License-Identifier: GPL-2.0-only
//! Public executable names remain independent of the composition-root crate names.
pub(crate) const CLI_PACKAGE: &str = "oblikovati-cli";
pub(crate) const GUI_PACKAGE: &str = "oblikovati-head";
pub(crate) const THUMBNAILER_PACKAGE: &str = "oblikovati-thumbnailer";
pub(crate) const CLI_BINARY: &str = CLI_PACKAGE;
pub(crate) const GUI_BINARY: &str = "oblikovati";
pub(crate) const THUMBNAILER_BINARY: &str = "oblikovati-thumbnailer";
pub(crate) const WINDOWS_THUMBNAILER_DLL: &str = "oblikovati_thumbnailer.dll";
pub(crate) const MACOS_THUMBNAILER_LIB: &str = "liboblikovati_thumbnailer.a";
pub(crate) const APPLICATION_TARGETS: [(&str, &str); 2] =
    [(CLI_PACKAGE, CLI_BINARY), (GUI_PACKAGE, GUI_BINARY)];

pub(crate) fn binary_filename(binary: &str, target: &str) -> String {
    let suffix = if target.contains("windows") {
        ".exe"
    } else {
        ""
    };
    format!("{binary}{suffix}")
}

/// Return `(stage_subdir, artifact_filename)` for the target's OS thumbnailer artifact.
pub(crate) fn thumbnailer_artifact(target: &str) -> (&'static str, &'static str) {
    if target.contains("windows") {
        return ("bin", WINDOWS_THUMBNAILER_DLL);
    }
    if target.contains("apple") {
        return ("lib", MACOS_THUMBNAILER_LIB);
    }
    ("bin", THUMBNAILER_BINARY)
}

#[test]
fn public_filenames_follow_the_target_instead_of_the_build_host() {
    for target in ["x86_64-unknown-linux-gnu", "aarch64-apple-darwin"] {
        assert_eq!(binary_filename(GUI_BINARY, target), "oblikovati");
        assert_eq!(binary_filename(CLI_BINARY, target), "oblikovati-cli");
    }
    assert_eq!(
        binary_filename(GUI_BINARY, "aarch64-pc-windows-msvc"),
        "oblikovati.exe"
    );
    assert_eq!(
        binary_filename(CLI_BINARY, "x86_64-pc-windows-msvc"),
        "oblikovati-cli.exe"
    );
    assert_eq!(
        thumbnailer_artifact("x86_64-unknown-linux-gnu"),
        ("bin", THUMBNAILER_BINARY)
    );
    assert_eq!(
        thumbnailer_artifact("x86_64-pc-windows-msvc"),
        ("bin", WINDOWS_THUMBNAILER_DLL)
    );
    assert_eq!(
        thumbnailer_artifact("aarch64-apple-darwin"),
        ("lib", MACOS_THUMBNAILER_LIB)
    );
}
