// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch toolbar and Helical Curve Properties dialog (#3918).
pub(crate) mod acad_picker;
pub(crate) mod bend_ui;
pub(crate) mod constraint_visibility_ui;
pub(crate) mod curve_on_face_ui;
pub(crate) mod dimension_ui;
pub mod equation_curve_ui;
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

impl DockableWindow for SpatialSketchToolbar {}

impl SpatialSketchToolbar {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(SPATIAL_BAR_TITLE, &self.dock)
    }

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
    pitch: String,
    revolutions: String,
    taper: String,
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
            self.pitch.clone_from(&seed.pitch);
            self.revolutions.clone_from(&seed.revolutions);
            self.taper.clone_from(&seed.taper);
        } else {
            self.edit_helix = None;
            self.axis_start = None;
            self.axis_end = None;
            self.start_point = None;
            self.diameter = "10 mm".into();
            self.pitch = "10 mm".into();
            self.revolutions = "1.000".into();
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
        crate::widget_abi::fit_viewport_properties(ui, HELICAL_TITLE, area, [300., 340.]);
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
        crate::theme::property_label(ui, "Definition");
        ui.text(self.definition.label());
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
        draw_field(ui, "Diameter", "##helix-diameter", &mut self.diameter);
        draw_field(ui, "Pitch", "##helix-pitch", &mut self.pitch);
        draw_field(
            ui,
            "Revolutions",
            "##helix-revolutions",
            &mut self.revolutions,
        );
        draw_field(ui, "Taper", "##helix-taper", &mut self.taper);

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
            && let Some(req) = request
        {
            self.submitted = true;
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CommitHelicalCurve(Box::new(req)),
            ));
        }
        ui.same_line();
        if crate::widget_abi::button(ui, "Cancel", [64., 28.])
            || (ui.is_window_focused() && ui.is_key_pressed_no_repeat(imgui::Key::Escape))
        {
            self.close(actions);
        }
    }

    fn current_request(
        &self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Option<GuiHelicalCurveRequest> {
        Some(GuiHelicalCurveRequest {
            document,
            sketch,
            edit_helix: self.edit_helix,
            axis_start: self.axis_start?,
            axis_end: self.axis_end?,
            start_point: self.start_point?,
            definition: self.definition,
            diameter: self.diameter.clone(),
            pitch: self.pitch.clone(),
            revolutions: self.revolutions.clone(),
            taper: self.taper.clone(),
        })
    }
}

fn draw_field(ui: &Ui, label: &str, id: &str, value: &mut String) {
    crate::theme::property_label(ui, label);
    let _width = ui.push_item_width(-1.);
    ui.input_text(id, value).build();
}
