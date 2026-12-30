// SPDX-License-Identifier: GPL-2.0-only
//! Project Cut Edges works at once: the edges where the plane of the open sketch cuts the solids go
//! onto the sketch, and the user selects nothing (#4430).

use super::{DesktopRuntime, shell_actions::requests::WireRequest};
use oblikovati_api::wire::{METHOD_SKETCH_PROJECT_CUT_EDGES, ProjectCutEdgesArgs};
use oblikovati_gui::GuiConstraintDialogKind;
use oblikovati_workspace::DocumentFiles;

pub(super) const PROJECT_CUT_EDGES: &str = "Sketch.ProjectCutEdges";
/// The part has this text in its refusal when the plane is outside of all bodies.
const NO_CUT: &str = "cuts no solid";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Project the cut edges. When the plane cuts nothing, a notice tells it.
    pub(super) fn project_cut_edges(&mut self) -> Result<(), String> {
        let (index, sketch) = self
            .active_sketch_index()
            .zip(self.active_sketch())
            .ok_or("Project Cut Edges: expected an open sketch")?;
        let args = ProjectCutEdgesArgs {
            sketch_index: index,
        };
        let request = WireRequest::new(METHOD_SKETCH_PROJECT_CUT_EDGES, &args)?;
        match self.run_request(&request) {
            Err(cause) if cause.contains(NO_CUT) => {
                self.open_constraint_dialog(GuiConstraintDialogKind::NoCutEdges(sketch));
            }
            done => done?,
        }
        self.status_message = "Ready".into();
        Ok(())
    }
}
