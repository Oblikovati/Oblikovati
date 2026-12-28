// SPDX-License-Identifier: GPL-2.0-only
//! Browser-row routing, status prompt selection, and exclusion checks for declarative 3D Sketch
//! tool panels (#4431).

use super::DesktopRuntime;
use crate::runtime::{assembly_panels_helpers, sketch3d_panels_helpers};
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{EQUATION_SYSTEM, GuiBrowserChoice, Sketch3DPanelKind, equation_in_system};
use oblikovati_workspace::DocumentFiles;

const INTERSECTION_SECOND_PROMPT: &str = "Click to create 3D intersection curve by plane.";
const PROJECT_DIRECTION_PROMPT: &str =
    "Select planar face, workplane, linear edge, sketch line or workaxis";
const SILHOUETTE_EXCLUDE_PROMPT: &str = "Select faces to exclude";
const ERROR_EDIT_ID: &str = "errorEdit";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The equation curve opens with the coordinate system of its last use.
    pub(super) fn sketch3d_spec(
        &self,
        kind: Sketch3DPanelKind,
        mode: ToolLaunchMode,
    ) -> PropertyPanelSpec {
        let mut spec = kind.panel_spec(mode);
        if kind == Sketch3DPanelKind::Point && self.spatial_dynamic_dimension() {
            super::dynamic::attach_point_dynamic_fields(&mut spec);
        } else if kind == Sketch3DPanelKind::Arc {
            super::dynamic::attach_arc_mode_buttons(&mut spec);
        }
        let system = self.frame.equation_system.as_deref();
        match system.filter(|_| kind == Sketch3DPanelKind::EquationCurve) {
            Some(system) => equation_in_system(spec, system),
            None => spec,
        }
    }

    /// Name the equations after the new coordinate system, and keep it for the next curve.
    pub(super) fn follow_equation_system(&mut self, field_id: &str, system: &str) {
        if field_id != EQUATION_SYSTEM {
            return;
        }
        self.frame.equation_system = Some(system.to_owned());
        let panel = self.shell.property_panel_mut();
        if let Some(spec) = panel.active_spec().cloned() {
            panel.update_spec(equation_in_system(spec, system));
        }
    }

    /// Auto-seed `Silhouette Curve` with the selected body (or the sole solid body in the part).
    pub(super) fn seed_silhouette_body(&mut self, kind: Sketch3DPanelKind) {
        if kind != Sketch3DPanelKind::SilhouetteCurve {
            return;
        }
        let Some(body_name) = self.preferred_silhouette_body() else {
            return;
        };
        let _ = self.record_sketch3d_panel_pick(&body_name, [0.0; 3]);
        self.status_message = kind.prompt().to_owned();
    }

    fn preferred_silhouette_body(&mut self) -> Option<String> {
        let bodies = self.active_body_rows().ok()?;
        let selected = self.selected_model_items();
        if let Some(body) = bodies.iter().find(|b| {
            let indexed = format!("body/{}", b.index);
            selected
                .iter()
                .any(|item| item == &indexed || item == &b.key || item == &b.name)
        }) {
            return Some(body.name.clone());
        }
        (bodies.len() == 1).then(|| bodies[0].name.clone())
    }

    pub(in crate::runtime) fn try_route_sketch3d_browser_choice(
        &mut self,
        choice: &GuiBrowserChoice,
    ) -> bool {
        let Some(kind) = self.sketch3d_panels.active_panel() else {
            return false;
        };
        match choice {
            GuiBrowserChoice::Origin(item) => {
                self.route_sketch3d_origin_row(kind, item.reference())
            }
            GuiBrowserChoice::Body { key, .. } => self.route_sketch3d_body_row(kind, key),
            GuiBrowserChoice::ToggleFeatureSelection(f) => {
                self.route_sketch3d_datum_feature(kind, *f)
            }
            _ => false,
        }
    }

    pub(in crate::runtime) fn try_route_sketch3d_browser_feature(
        &mut self,
        feature: DatumFeatureId,
    ) -> bool {
        self.sketch3d_panels
            .active_panel()
            .is_some_and(|kind| self.route_sketch3d_datum_feature(kind, feature))
    }

    fn route_sketch3d_datum_feature(
        &mut self,
        kind: Sketch3DPanelKind,
        feature: DatumFeatureId,
    ) -> bool {
        let Some(reference) = self.sketch3d_datum_reference(kind, feature) else {
            return false;
        };
        self.handle_sketch3d_viewport_pick(&reference, [0.0; 3]);
        true
    }

    fn sketch3d_datum_reference(
        &self,
        kind: Sketch3DPanelKind,
        feature: DatumFeatureId,
    ) -> Option<String> {
        let row = self
            .frame
            .projection
            .browser_features()
            .iter()
            .find(|row| row.id == feature)?;
        let prefix = datum_prefix_for_panel(kind, row.kind)?;
        Some(format!("{prefix}/{}", feature.0))
    }

    fn route_sketch3d_origin_row(&mut self, kind: Sketch3DPanelKind, reference: &str) -> bool {
        let accepted = match kind {
            Sketch3DPanelKind::IntersectionCurve => reference.starts_with("origin/plane/"),
            Sketch3DPanelKind::SilhouetteCurve | Sketch3DPanelKind::ProjectToSurface => {
                reference.starts_with("origin/axis/") || reference.starts_with("origin/plane/")
            }
            Sketch3DPanelKind::IncludeGeometry => true,
            _ => false,
        };
        if !accepted {
            return false;
        }
        self.handle_sketch3d_viewport_pick(reference, [0.0; 3]);
        true
    }

    fn route_sketch3d_body_row(&mut self, kind: Sketch3DPanelKind, key: &str) -> bool {
        if kind != Sketch3DPanelKind::SilhouetteCurve {
            return false;
        }
        let name = self.resolve_body_name(key);
        let already = self
            .sketch3d_panels
            .selector_picks("faces")
            .iter()
            .any(|(_, picked)| picked == &name);
        if !already {
            self.shell
                .property_panel_mut()
                .set_active_selector(Some("faces".into()));
            self.frame.sketch3d_selector_explicit = true;
            self.handle_sketch3d_viewport_pick(&name, [0.0; 3]);
        }
        true
    }

    fn resolve_body_name(&mut self, key: &str) -> String {
        self.active_body_rows()
            .ok()
            .and_then(|rows| rows.into_iter().find(|b| b.key == key || b.name == key))
            .map_or_else(|| key.to_owned(), |b| b.name)
    }

    pub(super) fn sketch3d_panel_status_after_pick(
        &self,
        kind: Sketch3DPanelKind,
        n: usize,
    ) -> String {
        use Sketch3DPanelKind as K;
        match kind {
            K::Dimension | K::IncludeGeometry => kind.prompt().into(),
            K::IntersectionCurve => self.intersection_status_after_pick(kind),
            K::ProjectToSurface | K::SilhouetteCurve => {
                self.surface_curve_status_after_pick(kind, n)
            }
            K::HelicalCurve => helical_status_after_pick(kind, n),
            K::Line if n >= 1 => {
                "Pick next point (Ctrl+R: Ortho Mode, Shift+Space: switch sketch plane)".into()
            }
            K::Arc => self.arc_status_after_pick(n).into(),
            _ => format!("{}: {n} selected", kind.title()),
        }
    }

    fn intersection_status_after_pick(&self, kind: Sketch3DPanelKind) -> String {
        if self.shell.property_panel().active_selector() == Some("secondSet") {
            INTERSECTION_SECOND_PROMPT.into()
        } else {
            kind.prompt().into()
        }
    }

    fn surface_curve_status_after_pick(&self, kind: Sketch3DPanelKind, n: usize) -> String {
        if kind == Sketch3DPanelKind::ProjectToSurface
            && !self.sketch3d_panels.selector_picks("curves").is_empty()
        {
            return PROJECT_DIRECTION_PROMPT.into();
        }
        if kind == Sketch3DPanelKind::SilhouetteCurve
            && !self
                .sketch3d_panels
                .selector_picks("excludeFaces")
                .is_empty()
        {
            return SILHOUETTE_EXCLUDE_PROMPT.into();
        }
        format!("{}: {n} selected", kind.title())
    }

    pub(super) fn sync_project_to_surface_direction_enabled(
        &mut self,
        kind: Sketch3DPanelKind,
        field_id: &str,
        choice: &str,
    ) {
        if kind != Sketch3DPanelKind::ProjectToSurface || field_id != "output" {
            return;
        }
        let panel = self.shell.property_panel_mut();
        if let Some(mut spec) = panel.active_spec().cloned() {
            if choice == "Project Along Vector" {
                spec.disabled_fields.remove("direction");
            } else {
                spec.disabled_fields.insert("direction".into());
            }
            panel.update_spec(spec);
        }
    }

    pub(super) fn sync_helical_curve_fields(
        &mut self,
        kind: Sketch3DPanelKind,
        field_id: &str,
        value: &str,
    ) {
        if kind != Sketch3DPanelKind::HelicalCurve {
            return;
        }
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        if self.apply_helix_change_to_spec(&mut spec, field_id, value) {
            self.shell.property_panel_mut().update_spec(spec);
        }
    }

    fn apply_helix_change_to_spec(
        &self,
        spec: &mut PropertyPanelSpec,
        field_id: &str,
        value: &str,
    ) -> bool {
        let Some(part) = self.workspace.active_document().and_then(|d| d.as_part()) else {
            return false;
        };
        let sketches = part.document().sketches();
        sketches.apply_helix_panel_field_change(spec, field_id, value)
    }

    pub(super) fn sync_spatial_dimension_panel(&mut self, update_expr: bool) {
        if self.sketch3d_panels.active_panel() != Some(Sketch3DPanelKind::Dimension) {
            return;
        }
        let Some(mut spec) = self.shell.property_panel().active_spec().cloned() else {
            return;
        };
        let ids: Vec<u64> = self
            .sketch3d_panels
            .selector_picks("entities")
            .iter()
            .filter_map(|(_, raw)| sketch3d_panels_helpers::parse_entity_id(raw).ok())
            .collect();
        if self.apply_dimension_preview_to_spec(&mut spec, &ids, update_expr) {
            self.shell.property_panel_mut().update_spec(spec);
        }
    }

    fn apply_dimension_preview_to_spec(
        &self,
        spec: &mut PropertyPanelSpec,
        ids: &[u64],
        update_expr: bool,
    ) -> bool {
        let Some(part) = self.workspace.active_document().and_then(|d| d.as_part()) else {
            return false;
        };
        let sketches = part.document().sketches().spatial_sketches();
        let Some(sketch) = sketches.iter().find(|s| s.editing()) else {
            return false;
        };
        sketch.sync_dimension_panel_spec(spec, ids, update_expr);
        true
    }

    pub(super) fn on_sketch3d_commit_err(&mut self, kind: Sketch3DPanelKind, err: &str) {
        let doc_name = self
            .workspace
            .active_document()
            .map(|doc| doc.display_name().trim())
            .filter(|name| !name.is_empty())
            .unwrap_or("Part");
        let formatted = format_sketch3d_commit_error(kind, doc_name, err);
        self.attach_sketch3d_error_edit_button(kind);
        self.on_panel_commit_err(formatted);
    }

    /// Expose an `Edit` action button on the panel when a surface-curve commit fails so the user
    /// can dismiss the error state and return to editing the selectors.
    fn attach_sketch3d_error_edit_button(&mut self, kind: Sketch3DPanelKind) {
        if !matches!(
            kind,
            Sketch3DPanelKind::IntersectionCurve | Sketch3DPanelKind::SilhouetteCurve
        ) {
            return;
        }
        let panel = self.shell.property_panel_mut();
        let Some(mut spec) = panel.active_spec().cloned() else {
            return;
        };
        if insert_error_edit_button(&mut spec) {
            panel.update_spec(spec);
        }
    }

    pub(super) fn try_handle_sketch3d_button_edit(
        &mut self,
        kind: Sketch3DPanelKind,
        field_id: &str,
    ) -> bool {
        if self.dismiss_sketch3d_error_edit(field_id) {
            return true;
        }
        if kind == Sketch3DPanelKind::HelicalCurve && field_id == "helixAddRow" {
            self.sync_helical_curve_fields(kind, field_id, "");
            return true;
        }
        kind == Sketch3DPanelKind::Arc && self.handle_arc_mode_button(field_id)
    }

    pub(super) fn maybe_note_panel_face_pick(
        &mut self,
        kind: Sketch3DPanelKind,
        target_id: Option<&str>,
        entity: &str,
    ) {
        if matches!(target_id, Some("faces" | "excludeFaces" | "face"))
            && entity.starts_with("face:")
        {
            self.note_panel_face_pick(kind);
        }
    }

    pub(in crate::runtime) fn finish_repl_pick_commit(
        &mut self,
        kind: Sketch3DPanelKind,
        entity: &str,
        point: [f64; 3],
    ) {
        if !super::dynamic::is_continuous_sketch3d_tool(kind) {
            drop(self.commit_sketch3d_panel(false));
            return;
        }
        if self.commit_sketch3d_panel(true).is_none() {
            return;
        }
        let mode = ToolLaunchMode::Create;
        let _ = self
            .workspace
            .start_command_in_repl(kind.command_id(), mode);
        self.continue_after_repl_pick_commit(kind, entity, point);
    }

    /// Dismiss the error-edit button when clicked; returns true if the field was `errorEdit`.
    pub(super) fn dismiss_sketch3d_error_edit(&mut self, field_id: &str) -> bool {
        if field_id != ERROR_EDIT_ID {
            return false;
        }
        let panel = self.shell.property_panel_mut();
        panel.clear_diagnostics();
        if let Some(mut spec) = panel.active_spec().cloned() {
            for section in &mut spec.sections {
                section.controls.retain(|c| c.id() != ERROR_EDIT_ID);
            }
            panel.update_spec(spec);
        }
        true
    }
}

fn insert_error_edit_button(spec: &mut PropertyPanelSpec) -> bool {
    let exists = spec
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .any(|c| c.id() == ERROR_EDIT_ID);
    if exists {
        return false;
    }
    let Some(section) = spec.sections.first_mut() else {
        return false;
    };
    section.controls.push(PanelControlSpec::Button {
        id: ERROR_EDIT_ID.into(),
        label: "Edit".into(),
        enabled: true,
    });
    true
}

pub(super) fn sketch3d_commit_status(
    kind: Sketch3DPanelKind,
    msg: String,
    keep_open: bool,
) -> String {
    match kind {
        Sketch3DPanelKind::Dimension | Sketch3DPanelKind::IncludeGeometry => kind.prompt().into(),
        Sketch3DPanelKind::IntersectionCurve
        | Sketch3DPanelKind::SilhouetteCurve
        | Sketch3DPanelKind::ProjectToSurface
            if !keep_open =>
        {
            "Ready".into()
        }
        _ => msg,
    }
}

fn format_sketch3d_commit_error(kind: Sketch3DPanelKind, doc_name: &str, err: &str) -> String {
    match kind {
        Sketch3DPanelKind::IntersectionCurve => {
            format!("Create Intersection Curve: Failed to create 3D intersection curve. ({err})")
        }
        Sketch3DPanelKind::SilhouetteCurve => {
            format!("{doc_name}: Errors occurred during update ({err})")
        }
        _ => err.to_owned(),
    }
}

fn helical_status_after_pick(kind: Sketch3DPanelKind, n: usize) -> String {
    match n {
        1 => "Select end point of helix axis".into(),
        2 => "Select helix start point".into(),
        _ => format!("{}: {n} selected", kind.title()),
    }
}

fn datum_prefix_for_panel(kind: Sketch3DPanelKind, row_kind: &str) -> Option<&'static str> {
    use Sketch3DPanelKind as K;
    match (kind, row_kind) {
        (
            K::IntersectionCurve | K::SilhouetteCurve | K::ProjectToSurface | K::IncludeGeometry,
            "Work Plane",
        ) => Some("plane"),
        (K::SilhouetteCurve | K::ProjectToSurface | K::IncludeGeometry, "Work Axis") => {
            Some("axis")
        }
        (K::IncludeGeometry, "Work Point") => Some("point"),
        _ => None,
    }
}

pub(in crate::runtime) fn dimension_wire_kind(spec: &PropertyPanelSpec) -> &'static str {
    let is_angle = spec.sections.iter().flat_map(|s| &s.controls).any(|c| {
        matches!(
            c,
            PanelControlSpec::QuantityInput {
                id,
                dimension: oblikovati_foundation::Dimension::Angle,
                ..
            } if id == "expression"
        )
    });
    if is_angle {
        oblikovati_api::types::DIM3_D_TWO_LINE_ANGLE.0.as_ref()
    } else {
        oblikovati_api::types::DIM3_D_LINE_LENGTH.0.as_ref()
    }
}

pub(in crate::runtime) fn dimension_wire_expression(spec: &PropertyPanelSpec) -> String {
    let raw = assembly_panels_helpers::spec_qty_expr(spec, "expression", "25 mm");
    let driven = assembly_panels_helpers::spec_toggle(spec, "driven", false);
    if driven && !raw.trim().starts_with('(') {
        format!("({})", raw.trim())
    } else {
        raw
    }
}
