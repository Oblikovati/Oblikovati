// SPDX-License-Identifier: GPL-2.0-only
//! System Diagnostics: the graphics card, its driver, and the computer (#4405). The report has no
//! name of the user, of the computer, or of a file.

use super::{DesktopRuntime, note};
use crate::runtime::object_looks;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_workspace::DocumentFiles;

pub(super) const COMMAND: &str = "Tools.SystemDiagnostics";
const TITLE: &str = "System Diagnostics";
/// The value of a question that the system did not answer.
const UNAVAILABLE: &str = "unavailable";

/// The graphics card that draws the view. Without a window there is none.
#[derive(Clone, Debug, Default)]
pub(in crate::runtime) struct GraphicsAdapter {
    name: Option<String>,
    driver: Option<String>,
}

impl GraphicsAdapter {
    fn rows(&self) -> [(&'static str, String); 2] {
        let card = self.name.as_ref().map(|name| format!("{name} (active)"));
        let or_unavailable = |found: Option<String>| found.unwrap_or_else(|| UNAVAILABLE.into());
        [
            ("Graphics Card", or_unavailable(card)),
            ("Driver", or_unavailable(self.driver.clone())),
        ]
    }
}

fn computer_rows(version: &str) -> [(&'static str, String); 3] {
    let (system, processor) = (std::env::consts::OS, std::env::consts::ARCH);
    let threads = std::thread::available_parallelism();
    let threads = threads.map_or_else(|_| UNAVAILABLE.into(), |count| count.to_string());
    [
        ("Operating System", system.into()),
        ("Processor", format!("{processor}, {threads} threads")),
        ("Application Version", version.into()),
    ]
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The window tells the report which graphics card it uses.
    pub(in crate::runtime) fn keep_graphics_adapter(
        &mut self,
        name: String,
        driver: Option<String>,
    ) {
        self.frame.graphics = GraphicsAdapter {
            name: Some(name),
            driver,
        };
    }

    pub(super) fn system_report_panel(&self) -> PropertyPanelSpec {
        let rows = self.frame.graphics.rows().into_iter();
        let rows = rows.chain(computer_rows(&self.version));
        let notes = rows.map(|(label, value)| note(label, format!("{label}: {value}")));
        object_looks::options_panel([COMMAND, TITLE], notes.collect())
    }
}
