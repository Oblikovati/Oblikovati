// SPDX-License-Identifier: GPL-2.0-only
//! Mass Properties: the panel with the wanted values, and the report of the model (#4405).

use super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Inspect.MassProperties";
/// The panel of the report. It is no command: only OK in the first panel opens it.
const REPORT: &str = "Inspect.MassProperties.Report";
const NAME: &str = "Mass Properties";
const AREA: &str = "Surface Area";
const VOLUME: &str = "Volume";
const CENTROID: &str = "Centroid";
const WANTED: [&str; 3] = [AREA, VOLUME, CENTROID];
/// A surface has an area only as a wall. The thickness, in centimeters, does not change the area or
/// the centroid.
const WALL_CM: f64 = 1.0;

/// What the report tells about the bodies of the part.
#[derive(Clone, Copy, Debug, PartialEq)]
struct MassReport {
    area_mm2: f64,
    /// `None` when a body of the part is open.
    volume_mm3: Option<f64>,
    centroid_mm: [f64; 3],
}

fn section(command: &str, title: String, controls: Vec<PanelControlSpec>) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new(command, title);
    panel.sections.push(PanelSection {
        id: "mass".into(),
        title: NAME.into(),
        collapsed: false,
        controls,
    });
    panel
}

fn options_panel() -> PropertyPanelSpec {
    let wanted = WANTED.map(|name| PanelControlSpec::Toggle {
        id: name.into(),
        label: name.into(),
        checked: true,
    });
    section(COMMAND, format!("{NAME} Options"), wanted.into())
}

fn is_wanted(panel: &PropertyPanelSpec, name: &str) -> bool {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.any(|control| {
        matches!(control, PanelControlSpec::Toggle { id, checked: true, .. } if id == name)
    })
}

impl MassReport {
    /// The rows that the user asked for: the name and the value with its unit.
    fn rows(&self, is_wanted: impl Fn(&str) -> bool) -> Vec<(String, String)> {
        let volume = self.volume_mm3;
        let volume = volume.map_or_else(|| "open".into(), |it| format!("{it:.3} mm³"));
        let mut rows = vec![
            (AREA, AREA.to_owned(), format!("{:.3} mm²", self.area_mm2)),
            (VOLUME, VOLUME.to_owned(), volume),
        ];
        for (axis, value) in ["X", "Y", "Z"].into_iter().zip(self.centroid_mm) {
            let name = format!("{CENTROID} {axis}");
            rows.push((CENTROID, name, format!("{value:.3} mm")));
        }
        let wanted = rows.into_iter().filter(|(kind, ..)| is_wanted(kind));
        wanted.map(|(_, name, value)| (name, value)).collect()
    }

    fn panel(&self, options: &PropertyPanelSpec) -> PropertyPanelSpec {
        let rows = self.rows(|kind| is_wanted(options, kind));
        let names = rows.iter().map(|(name, _)| name.clone()).collect();
        let fields = rows
            .into_iter()
            .map(|(name, value)| PanelControlSpec::TextInput {
                id: name.clone(),
                label: name,
                value,
                required: false,
            });
        let mut panel = section(REPORT, NAME.into(), fields.collect());
        panel.disabled_fields = names;
        panel.actions.can_apply = false;
        panel
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the panel; `false` when `command` is another command.
    pub(super) fn try_mass_command(&mut self, command: &str) -> Result<bool, String> {
        if command != COMMAND {
            return Ok(false);
        }
        if !self.is_active_part() {
            return Err(format!("{NAME}: expected an open part"));
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.shell.open_property_panel(options_panel());
        self.status_message = "Select the properties of the report".into();
        Ok(true)
    }

    pub(super) fn mass_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| [COMMAND, REPORT].contains(&spec.command_id.as_str()))
    }

    /// OK shows the report, and OK in the report closes it. `false` when another panel is open.
    pub(super) fn commit_mass_panel(&mut self) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(panel) = spec.filter(|_| self.mass_panel_is_open()) else {
            return false;
        };
        if panel.command_id == REPORT {
            self.shell.close_property_panel();
            self.status_message = "Ready".into();
            return true;
        }
        match self.mass_report() {
            Ok(report) => {
                self.shell.open_property_panel(report.panel(&panel));
                self.status_message = format!("{NAME} of the part");
            }
            Err(reason) => self.status_message = reason,
        }
        true
    }

    fn mass_report(&mut self) -> Result<MassReport, String> {
        let bodies = self.listed_bodies()?;
        let solids = bodies.iter().filter(|body| body.solid).count();
        if bodies.is_empty() {
            return Err(format!("{NAME}: expected a part with a body, got none"));
        }
        let is_closed = solids == bodies.len();
        let all = self.model_mass(if is_closed { 0.0 } else { WALL_CM })?;
        // The wall of a surface must not move the centroid of the solids.
        let massive = match solids {
            0 => all.clone(),
            _ => self.model_mass(0.0)?,
        };
        let [x, y] = [massive.centroid_x_mm, massive.centroid_y_mm];
        Ok(MassReport {
            area_mm2: all.surface_area_mm2,
            volume_mm3: is_closed.then_some(all.volume_mm3),
            centroid_mm: [x, y, massive.centroid_z_mm],
        })
    }
}

#[cfg(test)]
#[path = "mass_report_tests.rs"]
mod tests;
