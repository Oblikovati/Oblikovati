// SPDX-License-Identifier: GPL-2.0-only
//! Query Edit: the left button opens the feature of an object, and the right button reports the
//! geometry of the object. The tool stays for the next object (#4405).

use crate::runtime::{DesktopRuntime, locators::PICKED};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{ModelItem, PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{DatumFeatureId, DocumentId, FeatureId};
use oblikovati_gui::{GuiCommandState, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Edit.QueryEdit";
const NAME: &str = "Query Edit";
/// The panel of the report. It is no command: only a click of the right button opens it.
const REPORT: &str = "Edit.QueryEdit.Report";
const PROMPT: &str = "Use [LEFT MOUSE] to edit construction history or [RIGHT MOUSE] to query.";
const NO_HISTORY: &str = "object has no construction history";
/// Tools with one input surface, and with one input curve: Query Edit picks as they do.
const PICKS: [&str; 2] = ["Inspect.MinMaxCurvature", "Inspect.CurveCurvature"];

fn report_panel(rows: Vec<(String, String)>) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(REPORT, "Information");
    panel.disabled_fields = rows.iter().map(|(name, _)| name.clone()).collect();
    let fields = rows
        .into_iter()
        .map(|(name, value)| PanelControlSpec::TextInput {
            id: name.clone(),
            label: name,
            value,
            required: false,
        });
    panel.sections.push(PanelSection {
        id: "object".into(),
        title: "Object".into(),
        collapsed: false,
        controls: fields.collect(),
    });
    panel.actions.can_apply = false;
    panel
}

/// A field keeps a curve as its edge or as its feature.
fn edge_keys(pick: &str, bodies: &[BodyInfo]) -> Vec<String> {
    match ModelItem::of(pick) {
        ModelItem::Geometry(it) => vec![it.key.to_owned()],
        ModelItem::FeatureRow(id) => {
            let bodies = bodies.iter().filter(|body| body.feature_id == id);
            bodies
                .filter_map(|body| body.edge_keys.clone())
                .flatten()
                .collect()
        }
        _ => vec![pick.to_owned()],
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn try_query_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        let front = self.workspace.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let document = part
            .map(|it| it.id())
            .ok_or("Query Edit: expected an open part")?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.query_edit = Some(document);
        self.status_message = PROMPT.into();
        Ok(true)
    }

    /// The tool waits while the panel of a feature is open, because that panel has the clicks.
    fn query_takes_clicks(&self) -> bool {
        let front = self.workspace.active_document_id();
        let runs = self.frame.query_edit.is_some() && self.frame.query_edit == front;
        runs && self.workspace.repl().active_tool().is_none()
    }

    /// Open the feature of the object at the pixel; `false` when the tool does not take the click.
    pub(in crate::runtime) fn press_query_edit(&mut self, position: [i32; 2]) -> bool {
        if !self.query_takes_clicks() || self.view_is_covered(position) {
            return false;
        }
        if let Err(reason) = self.edit_history_at(position) {
            self.status_message = reason;
        }
        true
    }

    fn edit_history_at(&mut self, position: [i32; 2]) -> Result<(), String> {
        let Some(body) = self.body_row_at(position)? else {
            self.status_message = PROMPT.into();
            return Ok(());
        };
        let feature = body.feature_id;
        self.refresh_document_projection();
        let edit = GuiShellAction::OpenFeatureEdit(DatumFeatureId(feature));
        if !edit.enabled(&self.build_frame_commands()) {
            return Err(NO_HISTORY.into());
        }
        let feature = FeatureId::new(feature).map_err(|cause| cause.to_string())?;
        let document = self.frame.query_edit;
        let opened = self.open_feature_edit(feature);
        // The panel ended the tools of the view, but this one continues after the panel closes.
        self.frame.query_edit = document;
        opened
    }

    /// The view shows the input curves of the feature that the tool opened, also after the user picks
    /// a different one.
    pub(in crate::runtime) fn note_query_inputs<'a>(
        &mut self,
        picks: impl Iterator<Item = &'a String>,
    ) {
        self.frame.query_inputs.clear();
        let Some(document) = self.frame.query_edit else {
            return;
        };
        let bodies = self.listed_bodies().unwrap_or_default();
        let keys: Vec<String> = picks.flat_map(|pick| edge_keys(pick, &bodies)).collect();
        if let Ok(part) = self.workspace.evaluate_part(document) {
            let curves = keys.iter().filter_map(|key| part.edge_points(key));
            self.frame.query_inputs = curves.collect();
        }
    }

    pub(in crate::runtime) fn draw_query_inputs(&self, commands: &mut GuiCommandState) {
        for curve in &self.frame.query_inputs {
            let pixels = curve.iter().map(|at| self.badge_pixel(*at));
            if let Some(pixels) = pixels.collect::<Option<Vec<_>>>() {
                commands.gizmo_lines.push((pixels, PICKED, String::new()));
            }
        }
    }

    /// Report the object at the pixel; `false` when the tool does not take the click.
    pub(in crate::runtime) fn query_object_at(&mut self, position: [i32; 2]) -> bool {
        if !self.query_takes_clicks() || self.view_is_covered(position) {
            return false;
        }
        let shown = self.show_object_report(position);
        self.status_message = shown.err().unwrap_or_else(|| PROMPT.into());
        true
    }

    fn show_object_report(&mut self, position: [i32; 2]) -> Result<(), String> {
        let Some(item) = self.queried_item(position)? else {
            return Ok(());
        };
        let document: Option<DocumentId> = self.frame.query_edit;
        let document = document.ok_or_else(|| format!("{NAME}: expected a running tool"))?;
        let evaluated = self.workspace.evaluate_part(document);
        let rows = evaluated
            .map_err(|cause| cause.to_string())?
            .object_report(&item)?;
        self.shell.open_property_panel(report_panel(rows));
        Ok(())
    }

    /// The surface at the pixel, or the curve when no surface is there.
    fn queried_item(&mut self, position: [i32; 2]) -> Result<Option<String>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        for command in PICKS {
            let sight = ([ray.origin, ray.direction], spans.as_slice(), aperture);
            let found = self.workspace.pick_locator_anchor((command, 0, &[]), sight);
            let found = found.map_err(|cause| cause.to_string())?;
            if found.is_some() {
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// Escape ends the tool and closes its report.
    pub(in crate::runtime) fn end_query_edit(&mut self) -> bool {
        let runs = self.query_takes_clicks();
        if runs {
            self.frame.query_edit = None;
            self.commit_query_panel();
            self.status_message = "Ready".into();
        }
        runs
    }

    pub(in crate::runtime) fn query_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == REPORT)
    }

    /// The open panel only reports values: the mass of the part, or the geometry of an object.
    pub(in crate::runtime) fn report_panel_is_open(&self) -> bool {
        self.mass_panel_is_open() || self.query_panel_is_open()
    }

    /// OK closes the report and keeps the tool. `false` when another panel is open.
    pub(in crate::runtime) fn commit_query_panel(&mut self) -> bool {
        let is_open = self.query_panel_is_open();
        if is_open {
            self.shell.close_property_panel();
        }
        is_open
    }
}

#[cfg(test)]
#[path = "query_edit_tests.rs"]
mod tests;
