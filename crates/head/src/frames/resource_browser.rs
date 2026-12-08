// SPDX-License-Identifier: GPL-2.0-only
//! Open a product resource or local directory with the system desktop.
use std::{
    path::{Path, PathBuf},
    process::Command,
};

pub(super) fn open(url: &str) -> Result<(), String> {
    spawn_reaped(browser_command(url)?)
        .map_err(|error| format!("Team Web {url:?}: expected a working system browser: {error}"))
}

pub(crate) fn reveal_file(file: &Path) -> Result<(), String> {
    let command = reveal_command(file, directory_opener()?)?;
    spawn_reaped(command)
        .map_err(|error| format!("file {file:?}: expected a working file manager: {error}"))
}

fn reveal_command(file: &Path, opener: PathBuf) -> Result<Command, String> {
    if !file.is_absolute() {
        return Err(format!("file {file:?}: expected an absolute file path"));
    }
    let directory = file
        .parent()
        .ok_or_else(|| format!("file {file:?}: expected a parent directory"))?;
    if !directory.is_dir() {
        return Err(format!(
            "directory {directory:?}: expected an existing absolute directory"
        ));
    }
    if cfg!(target_os = "windows") {
        let mut command = Command::new(opener);
        let mut arg = std::ffi::OsString::from("/select,");
        arg.push(file.as_os_str());
        command.arg(arg);
        return Ok(command);
    }
    directory_command(directory, opener)
}

fn directory_command(directory: &Path, opener: PathBuf) -> Result<Command, String> {
    if !directory.is_absolute() || !directory.is_dir() {
        return Err(format!(
            "directory {directory:?}: expected an existing absolute directory"
        ));
    }
    let mut command = Command::new(opener);
    command.arg(directory);
    Ok(command)
}

fn spawn_reaped(mut command: Command) -> std::io::Result<()> {
    let mut child = command.spawn()?;
    // The system opener can outlive the GUI request.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

fn browser_command(url: &str) -> Result<Command, String> {
    if !url.starts_with("https://") || url.len() == 8 || url.chars().any(char::is_whitespace) {
        return Err(format!(
            "Team Web URL {url:?}: expected an HTTPS resource URL"
        ));
    }
    let mut command = Command::new(system_opener()?);
    if cfg!(target_os = "windows") {
        command.arg("url.dll,FileProtocolHandler");
    }
    command.arg(url);
    Ok(command)
}

#[cfg(target_os = "linux")]
fn system_opener() -> Result<PathBuf, String> {
    let paths = [
        "/usr/bin/xdg-open",
        "/usr/local/bin/xdg-open",
        "/bin/xdg-open",
    ];
    paths
        .into_iter()
        .map(PathBuf::from)
        .find(|path| path.is_file())
        .ok_or_else(|| format!("desktop opener: expected xdg-open in {paths:?}"))
}

#[cfg(target_os = "linux")]
fn directory_opener() -> Result<PathBuf, String> {
    system_opener()
}

#[cfg(target_os = "windows")]
fn system_opener() -> Result<PathBuf, String> {
    Ok(system_root()?.join(r"System32\rundll32.exe"))
}

#[cfg(target_os = "windows")]
fn directory_opener() -> Result<PathBuf, String> {
    Ok(system_root()?.join("explorer.exe"))
}

#[cfg(target_os = "windows")]
fn system_root() -> Result<PathBuf, String> {
    let root =
        std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from(r"C:\Windows"), PathBuf::from);
    if !root.is_absolute() {
        return Err(format!(
            "SystemRoot {root:?}: expected an absolute Windows directory"
        ));
    }
    Ok(root)
}

#[cfg(target_os = "macos")]
fn system_opener() -> Result<PathBuf, String> {
    Ok(PathBuf::from("/usr/bin/open"))
}

#[cfg(target_os = "macos")]
fn directory_opener() -> Result<PathBuf, String> {
    system_opener()
}

#[cfg(target_arch = "wasm32")]
fn system_opener() -> Result<PathBuf, String> {
    Err("desktop opener: external process launch is unavailable in WebAssembly".into())
}

#[cfg(target_os = "macos")]
fn system_opener() -> Result<PathBuf, String> {
    Ok(PathBuf::from("/usr/bin/open"))
}

#[cfg(target_os = "macos")]
fn directory_opener() -> Result<PathBuf, String> {
    system_opener()
}

#[cfg(target_arch = "wasm32")]
fn directory_opener() -> Result<PathBuf, String> {
    system_opener()
}

#[cfg(test)]
#[test]
fn resource_browser_refuses_non_https_and_whitespace() {
    for url in ["file:///home/report", "https://", "https://example.org/a b"] {
        let error = browser_command(url).unwrap_err();
        assert!(error.contains(&format!("{url:?}")), "{error}");
    }
}

#[cfg(test)]
#[test]
fn file_manager_receives_the_directory_as_one_argument() {
    let folder = tempfile::Builder::new()
        .prefix("Part (metric) ")
        .tempdir()
        .unwrap();
    let command = directory_command(folder.path(), "file-manager".into()).unwrap();
    assert_eq!(
        command.get_args().collect::<Vec<_>>(),
        [folder.path().as_os_str()]
    );
    let missing = folder.path().join("missing");
    assert!(directory_command(&missing, "file-manager".into()).is_err());
    assert!(directory_command(Path::new("relative"), "file-manager".into()).is_err());
}

#[cfg(test)]
#[test]
fn reveal_command_targets_saved_file_location() {
    let folder = tempfile::Builder::new()
        .prefix("Assembly (metric) ")
        .tempdir()
        .unwrap();
    let file = folder.path().join("suppression-two-occurrences.oad");
    let command = reveal_command(&file, "file-manager".into()).unwrap();
    let args: Vec<_> = command.get_args().collect();
    if cfg!(target_os = "windows") {
        let mut expected = std::ffi::OsString::from("/select,");
        expected.push(file.as_os_str());
        assert_eq!(args, [expected.as_os_str()]);
    } else {
        assert_eq!(args, [folder.path().as_os_str()]);
    }
    assert!(reveal_command(Path::new("relative/file.oad"), "file-manager".into()).is_err());
    let missing_dir = folder.path().join("missing").join("file.oad");
    assert!(reveal_command(&missing_dir, "file-manager".into()).is_err());
}
