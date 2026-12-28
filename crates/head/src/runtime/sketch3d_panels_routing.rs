// SPDX-License-Identifier: GPL-2.0-only
//! Browser-row routing, status prompt selection, and exclusion checks for declarative 3D Sketch
//! tool panels (#4431).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PropertyPanelSpec, ToolLaunchMode};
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

    /// Route a Model Browser selection into the active declarative 3D Sketch panel.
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
            _ => false,
        }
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
        let panel = self.shell.property_panel_mut();
        let Some(mut spec) = (kind == Sketch3DPanelKind::HelicalCurve)
            .then(|| panel.active_spec().cloned())
            .flatten()
        else {
            return;
        };
        if apply_helix_field_change(&mut spec, field_id, value) {
            panel.update_spec(spec);
        }
    }

    pub(super) fn on_sketch3d_commit_err(&mut self, kind: Sketch3DPanelKind, err: &str) {
        let formatted = format_sketch3d_commit_error(kind, err);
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

fn format_sketch3d_commit_error(kind: Sketch3DPanelKind, err: &str) -> String {
    match kind {
        Sketch3DPanelKind::IntersectionCurve => {
            format!("Create Intersection Curve: Failed to create 3D intersection curve. ({err})")
        }
        Sketch3DPanelKind::SilhouetteCurve => {
            format!("Part1: Errors occurred during update ({err})")
        }
        _ => err.to_owned(),
    }
}

fn set_field_disabled(spec: &mut PropertyPanelSpec, id: &str, disabled: bool) {
    if disabled {
        spec.disabled_fields.insert(id.into());
    } else {
        spec.disabled_fields.remove(id);
    }
}

fn set_qty_expr(spec: &mut PropertyPanelSpec, field_id: &str, expr: &str) {
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::QuantityInput { id, expression, .. } = control
            && id == field_id
        {
            *expression = expr.into();
        }
    }
}

fn helical_status_after_pick(kind: Sketch3DPanelKind, n: usize) -> String {
    match n {
        1 => "Select end point of helix axis".into(),
        2 => "Select helix start point".into(),
        _ => format!("{}: {n} selected", kind.title()),
    }
}

fn apply_helix_field_change(spec: &mut PropertyPanelSpec, field_id: &str, value: &str) -> bool {
    match field_id {
        "mode" => apply_helix_definition_mode(spec, value),
        "startCondition" => apply_helix_end_condition(spec, "start", value),
        "endCondition" => apply_helix_end_condition(spec, "end", value),
        "helixType" => apply_helix_type_mode(spec, value),
        "helixAddRow" => append_helix_table_row(spec),
        _ => false,
    }
}

fn apply_helix_definition_mode(spec: &mut PropertyPanelSpec, mode: &str) -> bool {
    let (flags, pitch) = match mode {
        "Pitch and Revolution" => ([true, false, false, false], None),
        "Pitch and Height" => ([false, false, true, false], None),
        "Revolution and Height" => ([false, true, false, false], Some("10000 mm")),
        "Spiral" => ([true, false, false, true], Some("10000 mm")),
        _ => return false,
    };
    for (id, dis) in ["height", "pitch", "revolutions", "taper"]
        .into_iter()
        .zip(flags)
    {
        set_field_disabled(spec, id, dis);
    }
    if let Some(expr) = pitch {
        set_qty_expr(spec, "pitch", expr);
    }
    true
}

fn apply_helix_end_condition(spec: &mut PropertyPanelSpec, prefix: &str, value: &str) -> bool {
    let disabled = value != "Flat";
    set_field_disabled(spec, &format!("{prefix}TransitionAngle"), disabled);
    set_field_disabled(spec, &format!("{prefix}FlatAngle"), disabled);
    true
}

fn helix_cell(row_id: &str, col: &str, val: String) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: format!("{row_id}_{col}"),
        label: col.into(),
        value: val,
        required: false,
    }
}

fn helix_table_row(index: usize) -> (String, Vec<PanelControlSpec>) {
    let row_id = format!("helixRow{index}");
    let cells = vec![
        PanelControlSpec::Note {
            id: format!("{row_id}_label"),
            text: format!("Row {index}"),
        },
        helix_cell(&row_id, "Pitch", "10 mm".into()),
        helix_cell(&row_id, "Revolutions", format!("{index}.000")),
        helix_cell(&row_id, "Diameter", "10 mm".into()),
        helix_cell(&row_id, "Height", format!("{} mm", index * 10)),
    ];
    (row_id, cells)
}

fn apply_helix_type_mode(spec: &mut PropertyPanelSpec, mode: &str) -> bool {
    const SCALARS: &[&str] = &["diameter", "height", "pitch", "revolutions", "taper"];
    let Some(section) = spec.sections.first_mut() else {
        return false;
    };
    section
        .controls
        .retain(|c| !matches!(c.id(), "helixTable" | "helixAddRow"));
    if mode == "Variable" {
        section.controls.retain(|c| !SCALARS.contains(&c.id()));
        section.controls.push(helix_variable_table());
        section.controls.push(PanelControlSpec::Button {
            id: "helixAddRow".into(),
            label: "Click to add".into(),
            enabled: true,
        });
    }
    true
}

fn helix_variable_table() -> PanelControlSpec {
    const COLS: &[&str] = &["Row", "Pitch", "Revolutions", "Diameter", "Height"];
    PanelControlSpec::Table {
        id: "helixTable".into(),
        columns: COLS.iter().map(|s| (*s).into()).collect(),
        rows: vec![helix_table_row(1), helix_table_row(2)],
        row_actions: Vec::new(),
    }
}

fn append_helix_table_row(spec: &mut PropertyPanelSpec) -> bool {
    for control in spec.sections.iter_mut().flat_map(|s| &mut s.controls) {
        if let PanelControlSpec::Table { id, rows, .. } = control
            && id == "helixTable"
        {
            rows.push(helix_table_row(rows.len() + 1));
            return true;
        }
    }
    false
}
