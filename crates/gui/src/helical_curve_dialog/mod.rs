// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch toolbar and Helical Curve Properties dialog (#3918).
pub(crate) mod acad_picker;
pub(crate) mod bend_ui;
pub(crate) mod constraint_visibility_ui;
pub(crate) mod curve_on_face_ui;
pub(crate) mod dimension_ui;
pub mod equation_curve_ui;
pub mod helix_ui;
pub(crate) mod include_geometry_ui;
pub(crate) mod insert_points_ui;
pub(crate) mod intersection_curve_ui;
pub mod line_types;
pub(crate) mod line_ui;
pub(crate) mod mirror_ui;
pub(crate) mod point_ui;
pub(crate) mod project_to_surface_ui;
pub mod silhouette_types;
pub(crate) mod silhouette_ui;
pub(crate) mod spline_ui;
pub mod transform_types;
pub(crate) mod transform_ui;
pub mod types;

use crate::{
    GuiCommandState, GuiShellAction, application::document_creation::workspaces::WorkspaceArea,
    dockable_window::DockableWindow,
};
use helix_ui::{GuiHelicalCurveTableRow, GuiHelixEndCondition};
use imgui::Ui;
use oblikovati_model::{document_sketch::DocumentSketchId, sketch::SketchEntityId};
use types::{
    GuiHelicalCurveDefinition, GuiHelicalCurvePreview, GuiHelicalCurveRequest,
    GuiSpatialSketchAction,
};

const HELICAL_TITLE: &str = "Helical Curve";
const SPATIAL_BAR_TITLE: &str = "3D Sketch";

#[derive(Default)]
pub(crate) struct SpatialSketchToolbar {
    dock: crate::dockable_lifecycle::DockableState,
}

impl crate::dockable_window::DockableWindow for SpatialSketchToolbar {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    SpatialSketchToolbar,
    SPATIAL_BAR_TITLE
);

impl SpatialSketchToolbar {
    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let active = state.active_spatial_sketch.is_some();
        self.dock.set_open(active);
        if !active {
            return;
        }
        crate::widget_abi::fit_viewport_properties(ui, SPATIAL_BAR_TITLE, area, [260., 76.]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, SPATIAL_BAR_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            let open_helix =
                GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenHelicalCurve);
            let disabled = ui.begin_disabled(!open_helix.dispatchable(state));
            if crate::widget_abi::button(ui, "Helical Curve", [112., 28.]) {
                actions.push(open_helix);
            }
            drop(disabled);
            ui.same_line();
            let finish = GuiShellAction::SpatialSketch(GuiSpatialSketchAction::Finish);
            let disabled = ui.begin_disabled(!finish.dispatchable(state));
            if crate::widget_abi::button(ui, "Finish 3D Sketch", [122., 28.]) {
                actions.push(finish);
            }
            drop(disabled);
        });
        if !open {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::Finish,
            ));
        }
    }
}

#[derive(Default)]
pub(crate) struct HelicalCurveDialog {
    dock: crate::dockable_lifecycle::DockableState,
    toolbar: SpatialSketchToolbar,
    insert_points: insert_points_ui::SpatialInsertPointsDialog,
    acad_picker: acad_picker::AcadImportPicker,
    document: Option<u64>,
    sketch: Option<DocumentSketchId>,
    edit_helix: Option<SketchEntityId>,
    definition: GuiHelicalCurveDefinition,
    axis_start: Option<[f64; 3]>,
    axis_end: Option<[f64; 3]>,
    start_point: Option<[f64; 3]>,
    diameter: String,
    height: String,
    pitch: String,
    revolutions: String,
    taper: String,
    table_mode: bool,
    table_rows: Vec<GuiHelicalCurveTableRow>,
    selected_cell: Option<(usize, usize)>,
    editing_cell: Option<(usize, usize)>,
    seen_owner_open: bool,
    seen_owner_cell_edit: bool,
    start_cond: GuiHelixEndCondition,
    start_transition: String,
    start_flat: String,
    end_cond: GuiHelixEndCondition,
    end_transition: String,
    end_flat: String,
    last_pick_seq: u64,
    attempted: Option<GuiHelicalCurveRequest>,
    submitted: bool,
}

impl DockableWindow for HelicalCurveDialog {}

impl HelicalCurveDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(HELICAL_TITLE, &self.dock)?;
        self.toolbar.register_dockable(registry)
    }

    pub(crate) fn open(
        &mut self,
        state: &GuiCommandState,
        edit: Option<(DocumentSketchId, SketchEntityId)>,
    ) {
        let Some(document) = state.document else {
            return;
        };
        let Some(sketch) = edit.map(|(s, _)| s).or(state.active_spatial_sketch) else {
            return;
        };
        self.document = Some(document);
        self.sketch = Some(sketch);
        self.definition = GuiHelicalCurveDefinition::PitchAndRevolution;
        self.last_pick_seq = state
            .helical_curve_pick
            .as_ref()
            .map_or(0, |pick| pick.sequence);
        self.attempted = None;
        self.submitted = false;
        self.table_mode = false;
        self.table_rows = vec![
            GuiHelicalCurveTableRow::default_row(),
            GuiHelicalCurveTableRow::default_row(),
        ];
        self.selected_cell = None;
        self.editing_cell = None;
        self.seen_owner_open = false;
        self.seen_owner_cell_edit = false;
        self.start_cond = GuiHelixEndCondition::Natural;
        self.start_transition = "90 deg".into();
        self.start_flat = "90 deg".into();
        self.end_cond = GuiHelixEndCondition::Natural;
        self.end_transition = "90 deg".into();
        self.end_flat = "90 deg".into();
        if let Some((s, h)) = edit
            && let Some(seed) = state
                .browser
                .as_ref()
                .and_then(|b| b.helical_curve_edits.get(&(s.0, h.0)))
        {
            self.edit_helix = Some(h);
            self.axis_start = Some(seed.axis_start);
            self.axis_end = Some(seed.axis_end);
            self.start_point = Some(seed.start_point);
            self.diameter.clone_from(&seed.diameter);
            self.height = "10 mm".into();
            self.pitch.clone_from(&seed.pitch);
            self.revolutions.clone_from(&seed.revolutions);
            self.taper.clone_from(&seed.taper);
        } else {
            self.edit_helix = None;
            self.axis_start = None;
            self.axis_end = None;
            self.start_point = None;
            self.diameter = "10 mm".into();
            self.height = "10 mm".into();
            self.pitch = "10 mm".into();
            self.revolutions = "1.000 ul".into();
            self.taper = "0 deg".into();
        }
        self.dock.set_open(true);
    }

    pub(crate) fn is_opening(&self) -> bool {
        self.insert_points.is_opening() || self.acad_picker.is_opening()
    }

    pub(crate) fn open_insert_points(&mut self, state: &GuiCommandState) {
        self.insert_points.open(state);
    }

    pub(crate) fn open_acad_picker(&mut self, state: &GuiCommandState) {
        self.acad_picker.open_picker(state);
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.insert_points.close();
        self.acad_picker.close();
        if self.document.take().is_some() {
            self.sketch = None;
            self.edit_helix = None;
            self.attempted = None;
            self.submitted = false;
            self.selected_cell = None;
            self.editing_cell = None;
            self.seen_owner_open = false;
            self.seen_owner_cell_edit = false;
            self.dock.set_open(false);
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ClearHelicalCurve,
            ));
        }
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.acad_picker.synchronize(state);
        if self.document.is_none() {
            return;
        }
        if self.document != state.document || state.active_spatial_sketch != self.sketch {
            self.close(actions);
            return;
        }
        if let Some(line) = state.spatial_line.as_ref() {
            if line.helix.dialog_open {
                self.seen_owner_open = true;
            } else if self.seen_owner_open {
                self.close(actions);
                return;
            }
            if line.helix.table_cell_editing {
                self.seen_owner_cell_edit = true;
            } else if self.seen_owner_cell_edit && self.editing_cell.is_some() {
                self.selected_cell = None;
                self.editing_cell = None;
                self.seen_owner_cell_edit = false;
            }
        }
        if self.submitted && state.helical_curve_preview.is_none() {
            self.close(actions);
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.toolbar.panel(ui, state, area, actions);
        line_ui::draw_overlays(ui, state, area, actions);
        if actions.iter().any(|action| {
            matches!(
                action,
                GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenInsertPoints)
            )
        }) {
            self.insert_points.open(state);
        }
        self.insert_points.draw(ui, state, actions);
        if actions.iter().any(|action| {
            matches!(
                action,
                GuiShellAction::SpatialSketch(GuiSpatialSketchAction::StartInsertAcad)
            )
        }) {
            self.acad_picker.open_picker(state);
        }
        self.acad_picker.draw(ui, actions);
        let pending_open = actions.iter().rev().find_map(|action| match action {
            GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenHelicalCurve) => Some(None),
            GuiShellAction::SpatialSketch(GuiSpatialSketchAction::OpenEditHelicalCurve {
                sketch,
                helix,
            }) => Some(Some((*sketch, *helix))),
            _ => None,
        });
        if let Some(target) = pending_open {
            self.open(state, target);
        }
        let (Some(document), Some(sketch)) = (self.document, self.sketch) else {
            return;
        };
        self.ingest_pick(state, document);
        crate::widget_abi::fit_viewport_properties(ui, HELICAL_TITLE, area, [340., 440.]);
        let _border = crate::theme::property_window_border(ui);
        let mut open = true;
        Self::dockable_window(ui, HELICAL_TITLE, &mut open).build(|| {
            crate::theme::floating_property_shadow(ui);
            self.contents(ui, state, document, sketch, actions);
        });
        if !open {
            self.close(actions);
        }
    }

    fn ingest_pick(&mut self, state: &GuiCommandState, document: u64) {
        let Some(pick) = &state.helical_curve_pick else {
            return;
        };
        if pick.document != document || pick.sequence <= self.last_pick_seq {
            return;
        }
        self.last_pick_seq = pick.sequence;
        if self.axis_start.is_none() {
            self.axis_start = Some(pick.point);
        } else if self.axis_end.is_none() {
            self.axis_end = Some(pick.point);
        } else if self.start_point.is_none() {
            self.start_point = Some(pick.point);
        }
    }

    fn contents(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        document: u64,
        sketch: DocumentSketchId,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(_tabs) = ui.tab_bar("##helix-tabs") {
            let shape_tab = ui.tab_item("Helical Shape");
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::Tab,
                "Helical Shape",
                true,
            );
            if let Some(_shape) = shape_tab {
                self.draw_shape_tab(ui, actions);
            }
            let ends_tab = ui.tab_item("Helix Ends");
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::Tab,
                "Helix Ends",
                true,
            );
            if let Some(_ends) = ends_tab {
                helix_ui::draw_helix_ends_tab(
                    ui,
                    &mut self.start_cond,
                    &mut self.start_transition,
                    &mut self.start_flat,
                    &mut self.end_cond,
                    &mut self.end_transition,
                    &mut self.end_flat,
                );
            }
        }
        let request = self.current_request(document, sketch);
        if let Some(req) = &request
            && self.attempted.as_ref() != Some(req)
        {
            self.attempted = Some(req.clone());
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::PreviewHelicalCurve(Box::new(req.clone())),
            ));
        }
        if let Some(preview) = &state.helical_curve_preview
            && Some(&preview.request) == request.as_ref()
            && let GuiHelicalCurvePreview::Failed(cause) = &preview.result
        {
            let _err = ui.push_style_color(imgui::StyleColor::Text, [1., 0.25, 0.25, 1.]);
            ui.text_wrapped(cause);
        }
        let ready = request.as_ref().is_some_and(|req| {
            GuiSpatialSketchAction::CommitHelicalCurve(Box::new(req.clone())).enabled(state)
        });
        ui.separator();
        if crate::theme::property_accept(ui, ready)
            && let Some(req) = request.clone()
        {
            self.submitted = true;
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CommitHelicalCurve(Box::new(req)),
            ));
        }
        ui.same_line();
        let dis_apply = ui.begin_disabled(!ready);
        if crate::widget_abi::button(ui, "Apply", [64., 28.])
            && let Some(req) = request
        {
            self.axis_start = None;
            self.axis_end = None;
            self.start_point = None;
            self.attempted = None;
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ApplyHelicalCurve(Box::new(req)),
            ));
        }
        drop(dis_apply);
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [64., 28.]) {
            self.close(actions);
        }
    }

    fn draw_shape_tab(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        helix_ui::draw_type_group(
            ui,
            &mut self.table_mode,
            &mut self.table_rows,
            &mut self.editing_cell,
            actions,
        );
        ui.separator();
        if self.table_mode {
            helix_ui::draw_parameter_table(
                ui,
                &mut self.table_rows,
                &mut self.selected_cell,
                &mut self.editing_cell,
                actions,
            );
            return;
        }
        helix_ui::draw_definition_combo(
            ui,
            &mut self.definition,
            &mut self.height,
            &mut self.pitch,
            &mut self.revolutions,
            &mut self.taper,
            actions,
        );
        let prompt = if self.axis_start.is_none() {
            "Pick axis start point"
        } else if self.axis_end.is_none() {
            "Pick axis end point"
        } else if self.start_point.is_none() {
            "Pick helix start point"
        } else {
            "Axis and start point defined"
        };
        ui.text_disabled(prompt);
        ui.separator();
        helix_ui::draw_labeled_input(ui, "Diameter", "##helix-diameter", &mut self.diameter);
        let height_disabled = matches!(
            self.definition,
            GuiHelicalCurveDefinition::PitchAndRevolution | GuiHelicalCurveDefinition::Spiral
        );
        let _dis_h = ui.begin_disabled(height_disabled);
        helix_ui::draw_labeled_input(ui, "Height", "##helix-height", &mut self.height);
        drop(_dis_h);
        let pitch_disabled = self.definition == GuiHelicalCurveDefinition::RevolutionAndHeight;
        let _dis_p = ui.begin_disabled(pitch_disabled);
        helix_ui::draw_labeled_input(ui, "Pitch", "##helix-pitch", &mut self.pitch);
        drop(_dis_p);
        let rev_disabled = self.definition == GuiHelicalCurveDefinition::PitchAndHeight;
        let _dis_r = ui.begin_disabled(rev_disabled);
        helix_ui::draw_labeled_input(
            ui,
            "Revolutions",
            "##helix-revolutions",
            &mut self.revolutions,
        );
        drop(_dis_r);
        let taper_disabled = self.definition == GuiHelicalCurveDefinition::Spiral;
        let _dis_t = ui.begin_disabled(taper_disabled);
        helix_ui::draw_labeled_input(ui, "Taper", "##helix-taper", &mut self.taper);
        drop(_dis_t);
    }
}
