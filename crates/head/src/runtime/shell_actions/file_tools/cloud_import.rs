// SPDX-License-Identifier: GPL-2.0-only
//! Import Cloud: attach some of the points of a large scan file (#4405).

use super::{DesktopRuntime, FILE_NAME, text_field};
use crate::runtime::object_looks;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "File.ImportCloud";
const TITLE: &str = "Import Cloud";
const SAMPLING: &str = "Sampling";
const MOST: &str = "Max points";

pub(super) fn panel() -> PropertyPanelSpec {
    let controls = vec![
        text_field(FILE_NAME, String::new(), true),
        text_field(SAMPLING, "100".into(), true),
        text_field(MOST, "10 M".into(), true),
    ];
    object_looks::options_panel([COMMAND, TITLE], controls)
}

/// Read "50 M" or "2000".
fn points_of(text: &str) -> Result<f64, String> {
    let (number, factor) = match text.strip_suffix(['M', 'm']) {
        Some(number) => (number, 1e6),
        None => (text, 1.0),
    };
    let count = number.trim().parse().ok().map(|count: f64| count * factor);
    let count = count.filter(|count| (1.0..=5e7).contains(count));
    count.ok_or_else(|| format!("{MOST} {text:?}: expected a number from 1 to 50 M"))
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn import_cloud(&mut self, panel: &PropertyPanelSpec) -> Result<String, String> {
        let file = object_looks::text_of(panel, FILE_NAME)?;
        let percent = object_looks::number_of(panel, SAMPLING, [0.01, 100.0])?;
        let most = points_of(object_looks::text_of(panel, MOST)?)?;
        let limits = [f64::from(percent), most];
        let made = self.workspace.import_point_cloud(file, limits);
        let made = made.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        let count = made.total_point_count;
        Ok(format!("Imported {} with {count} points", made.name))
    }
}

#[cfg(test)]
#[path = "cloud_import_tests.rs"]
mod tests;
