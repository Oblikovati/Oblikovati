// SPDX-License-Identifier: GPL-2.0-only
//! Active-sketch degrees-of-freedom display toggle and indicator extraction.
use super::*;
use oblikovati_gui::GuiFreedomIndicator;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Toggle degrees-of-freedom indicators on the active edited sketch as an undoable edit.
    pub(in crate::owner) fn set_degrees_of_freedom_shown(
        &mut self,
        shown: bool,
    ) -> Result<(), String> {
        let edit = self.active_sketch_edit().ok_or_else(|| {
            format!("degrees of freedom shown {shown}: expected an edited sketch")
        })?;
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .set_sketch_degrees_of_freedom_shown(edit.sketch, shown)
            .map_err(|cause| cause.to_string())
    }

    /// Whether the active edited sketch currently shows degrees-of-freedom indicators.
    pub(in crate::owner) fn gui_degrees_of_freedom_shown(&self) -> bool {
        let Some(edit) = self.active_sketch_edit() else {
            return false;
        };
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return false;
        };
        session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .is_ok_and(|sketch| sketch.degrees_of_freedom_shown())
    }

    /// Collect unprojected freedom indicators for the active edited sketch when shown.
    pub(in crate::owner) fn gui_freedom_indicators(&self) -> Vec<GuiFreedomIndicator> {
        if !self.gui_degrees_of_freedom_shown() {
            return Vec::new();
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Vec::new();
        };
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return Vec::new();
        };
        let Ok(indicators) = session
            .snapshot()
            .sketch_freedom_indicators(edit.sketch, Default::default())
        else {
            return Vec::new();
        };
        indicators
            .into_iter()
            .map(|indicator| GuiFreedomIndicator {
                entity: indicator.entity,
                kind: indicator.kind,
                position: indicator.position,
                axes: indicator.axes,
                pixel: None,
                screen_axes: Vec::new(),
            })
            .collect()
    }
}
