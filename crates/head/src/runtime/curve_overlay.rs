// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the active part. A curve has no face, thus no triangle of the scene shows it (#4405).

use super::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiBrowserBody, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;

type Segments = Vec<[[f64; 3]; 2]>;

/// The visible curves of one state of a document.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ShownCurves {
    document: Option<(DocumentId, u64)>,
    pub(super) items: Vec<String>,
}

/// The lines of the curves. A zoom draws the overlay again, but it does not change the curves.
#[derive(Default)]
pub(super) struct SampledCurves {
    curves: ShownCurves,
    lines: Segments,
}

/// Each visible curve as a selected item. The rows of the browser obey Hide and the design view.
fn curve_items(browser: &GuiModelBrowser) -> Vec<String> {
    let visible = browser.curve_bodies.iter().filter(|body| body.visible);
    let item = |body: &GuiBrowserBody| format!("body/{}", body.index);
    visible.map(item).collect()
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn shown_curves(&self) -> ShownCurves {
        let active = self.workspace.active_document();
        ShownCurves {
            document: active.map(|document| (document.id(), document.generation())),
            items: self
                .frame
                .projection
                .browser()
                .map(curve_items)
                .unwrap_or_default(),
        }
    }

    /// The visible curves of the active part as lines.
    pub(super) fn curve_lines(&mut self) -> Segments {
        let curves = self.shown_curves();
        if self.frame.sampled_curves.curves != curves {
            let lines = self.sample_curves(&curves.items);
            self.frame.sampled_curves = SampledCurves { curves, lines };
        }
        self.frame.sampled_curves.lines.clone()
    }

    fn sample_curves(&mut self, items: &[String]) -> Segments {
        let mut lines = Segments::new();
        for item in items {
            match self.workspace.item_outline(item) {
                Ok(outline) => lines.extend(outline),
                Err(cause) => {
                    self.status_message = format!("The curve {item:?} is not shown: {cause}");
                }
            }
        }
        lines
    }
}
