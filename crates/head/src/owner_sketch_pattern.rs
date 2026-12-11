// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_sketch_pattern_overlay.rs"]
mod overlay;
#[path = "owner_sketch_pattern_pick.rs"]
mod pick;
use oblikovati_model::history::SketchRectangularPatternRequest;
use oblikovati_model::sketch_presentation::ViewportSketchPreview;
pub(in crate::owner) use pick::SketchPatternOwnerUi;
pub(in crate::owner) type PatternPreview = (
    crate::HeadSketchEdit,
    u64,
    oblikovati_model::sketch_presentation::ViewportSketchPreview,
);

impl_desktop_owner! {
    fn store_pattern_preview(
        &mut self,
        edit: crate::HeadSketchEdit,
        generation: u64,
        preview: oblikovati_session::SketchTransformPreview,
    ) -> Result<bool, String> {
        self.pattern_preview = Some((
            edit,
            generation,
            ViewportSketchPreview::Resolved {
                plane: edit.plane,
                geometry: Box::new(preview.geometry),
                members: preview.members,
            },
        ));
        Ok(true)
    }
    pub(super) fn preview_gui_pattern(
        &mut self,
        request: Option<SketchRectangularPatternRequest>,
    ) -> Result<bool, String> {
        let cleared = self.pattern_preview.take().is_some();
        self.pattern_ui.preview_request = request.clone();
        let Some(request) = request else {
            return Ok(cleared);
        };
        let (edit, generation) = self.pattern_context()?;
        let session = self.workspace_session(edit.document)?;
        let preview = session
            .preview_pattern_from_expressions(edit.sketch, request)
            .map_err(|cause| cause.to_string())?;
        self.store_pattern_preview(edit, generation, preview)
    }
    pub(super) fn create_gui_pattern(
        &mut self,
        request: SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.pattern_preview = None;
        self.pattern_ui.preview_request = None;
        let outcome = self.commit_gui_pattern(request);
        self.pattern_completed(outcome)
    }
    pub(super) fn preview_gui_pattern_edit(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.pattern_preview = None;
        self.pattern_ui.preview_request = Some(request.clone());
        let (edit, generation) = self.pattern_context()?;
        let session = self.workspace_session(edit.document)?;
        let preview = session
            .preview_pattern_edit_from_expressions(edit.sketch, pattern, request)
            .map_err(|cause| cause.to_string())?;
        self.store_pattern_preview(edit, generation, preview)
    }
    pub(super) fn edit_gui_pattern(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        self.pattern_preview = None;
        self.pattern_ui.preview_request = None;
        let outcome = self.commit_gui_pattern_edit(pattern, request);
        self.pattern_completed(outcome)
    }
    fn pattern_completed(&mut self, outcome: Result<bool, String>) -> Result<bool, String> {
        let serial = self
            .pattern_result
            .map_or(1, |(serial, _)| serial.saturating_add(1));
        self.pattern_result = Some((serial, outcome.is_ok()));
        outcome
    }
    fn commit_gui_pattern_edit(
        &mut self,
        pattern: oblikovati_model::sketch::SketchEntityId,
        request: SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        let (edit, _) = self.pattern_context()?;
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run_projected(
                "Edit rectangular sketch pattern",
                |snapshot, ids| {
                    snapshot.edit_pattern_from_expressions(edit.sketch, pattern, request, ids)
                },
                |_, edit| Ok(edit.pattern.id),
            )
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    fn commit_gui_pattern(
        &mut self,
        request: SketchRectangularPatternRequest,
    ) -> Result<bool, String> {
        let (edit, _) = self.pattern_context()?;
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run_projected(
                "Create rectangular sketch pattern",
                |snapshot, ids| snapshot.create_pattern_from_expressions(edit.sketch, request, ids),
                |_, pattern| Ok(pattern.id),
            )
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }
    fn pattern_context(&self) -> Result<(crate::HeadSketchEdit, u64), String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let session = self.workspace_session(edit.document)?;
        if self.sketch_tool.is_some() || session.in_transaction() {
            return Err(format!(
                "pattern in sketch {:?}: expected a ready sketch without an open transaction",
                edit.sketch
            ));
        }
        Ok((edit, generation))
    }
}
