// SPDX-License-Identifier: GPL-2.0-only
//! The curves of the active part. A curve has no face, thus no triangle of the scene shows it (#4405).

use super::DesktopRuntime;
use oblikovati_foundation::DocumentId;
use oblikovati_gui::{GuiBrowserBody, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;

type Segments = Vec<[[f64; 3]; 2]>;

/// A curve and its lines.
pub(super) type Outline = (String, Segments);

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
    outlines: Vec<Outline>,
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
                .filter(|_| !self.shows_only_sketch())
                .map(curve_items)
                .unwrap_or_default(),
        }
    }

    /// Each visible curve of the active part with its lines.
    pub(super) fn curve_outlines(&mut self) -> Vec<Outline> {
        let curves = self.shown_curves();
        if self.frame.sampled_curves.curves != curves {
            let outlines = self.sample_curves(&curves.items);
            self.frame.sampled_curves = SampledCurves { curves, outlines };
        }
        self.frame.sampled_curves.outlines.clone()
    }

    fn sample_curves(&mut self, items: &[String]) -> Vec<Outline> {
        let mut outlines = Vec::new();
        for item in items {
            match self.workspace.item_outline(item) {
                Ok(lines) => outlines.push((item.clone(), lines)),
                Err(cause) => {
                    self.status_message = format!("The curve {item:?} is not shown: {cause}");
                }
            }
        }
        outlines
    }
}
