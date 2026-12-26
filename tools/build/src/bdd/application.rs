// SPDX-License-Identifier: GPL-2.0-only
//! Build the application before the time limit of a live test starts.

use crate::{
    app::desktop_binary,
    executable_names::GUI_PACKAGE,
    process::{BuildResult, Runner},
};
use std::path::Path;

/// The variable with the path of the application that a live test starts.
pub(super) const BINARY_VARIABLE: &str = "OBK_BDD_BIN";
/// The live tests read one of these names; the person who sets it has built the application.
const GIVEN_BINARIES: [&str; 2] = [BINARY_VARIABLE, "OBK_BDD_DESKTOP_BINARY"];

/// Build the application and return the variable that gives its path to the live tests. `None` when
/// the caller gave a path.
///
/// Without it, the first live test compiled the application, and on a new machine that took more
/// than the time limit of 240 s of the test (PR #4444).
pub(super) fn build_application(
    root: &Path,
    runner: &dyn Runner,
    environment: &dyn Fn(&str) -> Option<String>,
) -> BuildResult<Option<(String, String)>> {
    if GIVEN_BINARIES
        .iter()
        .any(|name| environment(name).is_some())
    {
        return Ok(None);
    }
    let arguments = ["build", "--locked", "-p", GUI_PACKAGE, "--bins"];
    println!("+ cargo {}", arguments.join(" "));
    runner.stream_env(root, "cargo", &arguments, &[])?;
    let binary = desktop_binary(root)?;
    let binary = binary.to_string_lossy().into_owned();
    Ok(Some((BINARY_VARIABLE.to_owned(), binary)))
}
