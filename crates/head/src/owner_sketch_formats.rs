// SPDX-License-Identifier: GPL-2.0-only
#[path = "owner_sketch_geometry_format.rs"]
pub(super) mod geometry_format;
#[path = "owner_sketch_points_import.rs"]
pub(super) mod points_import;
use super::*;
use oblikovati_model::sketch::SketchCurveFormat;
impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn toggle_gui_sketch_format(
        &mut self,
        format: SketchCurveFormat,
    ) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| format!("{format:?}: expected an active sketch edit"))?;
        self.require_format_context(edit)?;
        if self.placement_state().is_none() && self.convert_current_format_picks(edit, format)? {
            return Ok(true);
        }
        self.flip_creation_format(format)?;
        self.refresh_formatted_placement();
        Ok(true)
    }
    fn convert_current_format_picks(
        &mut self,
        edit: crate::HeadSketchEdit,
        format: SketchCurveFormat,
    ) -> Result<bool, String> {
        // #3845: history invalidates handles; an empty live selection arms a mode, never rebinds them.
        if !self.has_live_format_picks(edit)? {
            return Ok(false);
        }
        let report = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .toggle_editor_curve_format(edit.sketch, format)
            .map_err(|cause| cause.to_string())?;
        if report.applicable.is_empty() {
            return Ok(false);
        }
        self.placement_notice(format!("{} applied.", format.label()));
        Ok(true)
    }
    fn has_live_format_picks(&self, edit: crate::HeadSketchEdit) -> Result<bool, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        Ok(!session.selected_sketch_picks(edit.sketch).is_empty())
    }
    pub(super) fn gui_sketch_format_available(&self) -> bool {
        if self.active_sketch_edit().is_none() {
            return false;
        }
        match self.placement_state() {
            Some(tool) => self.placement_context_valid(tool),
            None => self.sketch_tool.is_none(),
        }
    }
    fn require_format_context(&self, edit: crate::HeadSketchEdit) -> Result<(), String> {
        if !self.gui_sketch_format_available() {
            return Err(format!(
                "Format sketch {}: expected an idle editor or current placement tool",
                edit.sketch.0
            ));
        }
        if self
            .placement_state()
            .is_some_and(|tool| self.placement_context_valid(tool))
        {
            return Ok(());
        }
        self.require_edit_document(edit.document)
    }
    pub(super) fn require_format_tool(
        &self,
        tool: crate::SketchPlacementTool,
    ) -> Result<(), String> {
        if self.sketch_formats.construction && tool == crate::SketchPlacementTool::Point {
            return Err("Point with construction mode true: expected curve placement; construction points are unsupported".into());
        }
        Ok(())
    }
    fn flip_creation_format(&mut self, format: SketchCurveFormat) -> Result<(), String> {
        if format == SketchCurveFormat::Construction
            && !self.sketch_formats.construction
            && self
                .placement_state()
                .is_some_and(|tool| tool.tool == crate::SketchPlacementTool::Point)
        {
            return Err("Construction with active Point: expected a curve placement tool; construction points are unsupported".into());
        }
        match format {
            SketchCurveFormat::Construction => {
                self.sketch_formats.construction = !self.sketch_formats.construction
            }
            SketchCurveFormat::Centerline => {
                self.sketch_formats.centerline = !self.sketch_formats.centerline
            }
        }
        self.placement_notice(format!("{} creation mode changed.", format.label()));
        Ok(())
    }
    pub(super) fn toggle_selected_center_point(&mut self) -> Result<bool, String> {
        if self.sketch_tool.is_some() {
            return Ok(false);
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(false);
        };
        let target = self.sketch_memory.context.as_ref().and_then(|c| c.point);
        let Some((point, is_center)) = ({
            let session = self
                .files
                .workspace()
                .session(edit.document)
                .map_err(|cause| cause.to_string())?;
            let geometry = session
                .snapshot()
                .sketches
                .get(edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry();
            let selected = target.or_else(|| {
                session
                    .selected_sketch_picks(edit.sketch)
                    .into_iter()
                    .find_map(|pick| match pick.target() {
                        oblikovati_session::selection::SketchPickTarget::Entity(id)
                            if geometry.point(id).is_ok() =>
                        {
                            Some(id)
                        }
                        _ => None,
                    })
            });
            selected.map(|id| (id, geometry.is_center_point(id)))
        }) else {
            return Ok(false);
        };
        self.set_center_point_from_gui(point.0, !is_center)
    }
    fn refresh_formatted_placement(&mut self) {
        let state = self.sketch_tool.take();
        match state {
            Some(crate::sketch_tool::SketchToolState::Placement(mut tool)) => {
                tool.formats = self.sketch_formats.clone();
                match tool.refresh_creation_formats(&self.sketch_construction) {
                    Ok(()) => self.refresh_placement_fields(&mut tool),
                    Err(cause) => {
                        self.command_notice = Some(DesktopCommandNotice::PlacementFailed { cause })
                    }
                }
                self.sketch_tool = Some(crate::sketch_tool::SketchToolState::Placement(tool));
            }
            other => self.sketch_tool = other,
        }
    }
    pub(super) fn apply_gui_sketch_entity_format(
        &mut self,
        patch: &oblikovati_gui::GuiSketchEntityFormatPatch,
    ) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        let edit = self
            .active_sketch_edit()
            .ok_or_else(|| "Geometry Properties: expected an active sketch edit".to_owned())?;
        self.require_format_context(edit)?;
        let session_patch = match patch {
            oblikovati_gui::GuiSketchEntityFormatPatch::LineType(value) => {
                oblikovati_session::SketchEntityFormatPatch::LineType(value.clone())
            }
            oblikovati_gui::GuiSketchEntityFormatPatch::LineWeight(weight) => {
                oblikovati_session::SketchEntityFormatPatch::LineWeight(*weight)
            }
            oblikovati_gui::GuiSketchEntityFormatPatch::Color(color) => {
                oblikovati_session::SketchEntityFormatPatch::Color(*color)
            }
        };
        let changed = self
            .files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .apply_editor_entity_format(edit.sketch, session_patch)
            .map_err(|cause| cause.to_string())?;
        Ok(changed > 0)
    }
    pub(super) fn gui_sketch_entity_format(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
    ) -> oblikovati_gui::GuiSketchEntityFormatState {
        let Some(edit) = self.active_sketch_edit() else {
            return Default::default();
        };
        let Ok(placed) = session.snapshot().sketches.get(edit.sketch) else {
            return Default::default();
        };
        let geometry = placed.geometry();
        let owned = geometry.owned_entity_ids();
        let selected: Vec<_> = session
            .selected_sketch_picks(edit.sketch)
            .into_iter()
            .filter_map(|pick| match pick.target() {
                oblikovati_session::selection::SketchPickTarget::Entity(id)
                    if owned.contains(&id) =>
                {
                    Some(id)
                }
                _ => None,
            })
            .collect();
        let Some(&first_id) = selected.first() else {
            return Default::default();
        };
        let read_format = |id| {
            geometry
                .entity_format(id)
                .ok()
                .flatten()
                .cloned()
                .unwrap_or_default()
        };
        let first = read_format(first_id);
        let mut same_type = !first.line_type.0.is_empty();
        let mut same_weight = first.line_weight > 0.0;
        let first_color = (first.override_color.source
            == oblikovati_api::types::OVERRIDE_COLOR_SOURCE)
            .then_some([
                first.override_color.r,
                first.override_color.g,
                first.override_color.b,
            ]);
        let mut same_color = first_color.is_some();
        for &id in &selected[1..] {
            let other = read_format(id);
            if other.line_type != first.line_type {
                same_type = false;
            }
            if (other.line_weight - first.line_weight).abs() > 1e-6 {
                same_weight = false;
            }
            let other_color = (other.override_color.source
                == oblikovati_api::types::OVERRIDE_COLOR_SOURCE)
                .then_some([
                    other.override_color.r,
                    other.override_color.g,
                    other.override_color.b,
                ]);
            if other_color != first_color {
                same_color = false;
            }
        }
        oblikovati_gui::GuiSketchEntityFormatState {
            line_type: same_type.then(|| first.line_type.0.to_string()),
            line_weight: same_weight.then_some(first.line_weight),
            color: same_color.then_some(first_color).flatten(),
        }
    }
}
