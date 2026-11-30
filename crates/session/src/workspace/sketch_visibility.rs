// SPDX-License-Identifier: GPL-2.0-only
use super::SessionCommands;
use crate::{CommandError, TransactionObserver};
use oblikovati_model::{
    document_sketch::DocumentSketchId, history::DocumentSnapshot, sketch::SketchError,
};

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change one geometric relation glyph; example: `commands.set_constraint_glyph_visible(id, relation, false)?`.
    pub fn set_constraint_glyph_visible(
        &mut self,
        sketch: DocumentSketchId,
        relation: oblikovati_model::sketch::SketchConstraintId,
        visible: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.session
            .set_constraint_glyph_visible(sketch, relation, visible)
    }
}

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change one owned sketch's display state; example: `commands.set_sketch_visibility(id, false)?`.
    pub fn set_sketch_visibility(
        &mut self,
        sketch: DocumentSketchId,
        visible: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.session.set_sketch_visibility(sketch, visible)
    }
    /// Validate the metadata reply before adoption; example: `commands.set_sketch_visibility_projected(id, false, |reply| encode(reply?))?`.
    pub fn set_sketch_visibility_projected<R, E>(
        &mut self,
        sketch: DocumentSketchId,
        visible: bool,
        project: impl FnOnce(Result<&DocumentSnapshot, SketchError>) -> Result<R, E>,
    ) -> Result<R, CommandError<E>> {
        self.session
            .set_sketch_visibility_projected(sketch, visible, project)
    }
}

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Show or hide the relation marks; example: `commands.set_sketch_constraints_shown(id, true)?`.
    pub fn set_sketch_constraints_shown(
        &mut self,
        sketch: DocumentSketchId,
        shown: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.session.set_sketch_constraints_shown(sketch, shown)
    }
    /// Show or hide freedom indicators; example: `commands.set_sketch_degrees_of_freedom_shown(id, true)?`.
    pub fn set_sketch_degrees_of_freedom_shown(
        &mut self,
        sketch: DocumentSketchId,
        shown: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.session
            .set_sketch_degrees_of_freedom_shown(sketch, shown)
    }
}

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change one point's role; example: `commands.set_sketch_center_point(id, point, true)?`.
    pub fn set_sketch_center_point(
        &mut self,
        sketch: DocumentSketchId,
        point: oblikovati_model::sketch::SketchEntityId,
        center: bool,
    ) -> Result<(), CommandError<SketchError>> {
        self.session.set_sketch_center_point(sketch, point, center)
    }
}

impl<O: TransactionObserver> SessionCommands<'_, O> {
    /// Change how a sketch's lines are drawn; example: `commands.set_sketch_line_style(id, style)`.
    pub fn set_sketch_line_style(
        &mut self,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        style: oblikovati_model::document_sketch::SketchLineStyle,
    ) -> Result<(), crate::CommandError<oblikovati_model::sketch::SketchError>> {
        self.session.set_sketch_line_style(sketch, style)
    }
    /// Name a design view of this document; example: `commands.create_design_view("Front")`.
    pub fn create_design_view(&mut self, name: &str) -> Result<(), CommandError<SketchError>> {
        self.session.create_design_view(name)
    }
    /// Store or clear the active part design view's section view.
    pub fn set_active_part_section_view(
        &mut self,
        section: Option<oblikovati_model::part_design_view::PartDesignViewSection>,
    ) -> Result<(), CommandError<SketchError>> {
        self.session.set_active_part_section_view(section)
    }
}
