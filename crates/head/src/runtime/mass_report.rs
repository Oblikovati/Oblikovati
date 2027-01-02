// SPDX-License-Identifier: GPL-2.0-only
//! Mass Properties: the panel with the wanted values, and the report of the model (#4405).

#[path = "mass_options.rs"]
mod options;

use super::DesktopRuntime;
use oblikovati_api::{
    types::WORK_POINT_POSITION,
    wire::{CreateWorkPointArgs, METHOD_WORK_POINTS_CREATE, MassPropertiesResult},
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use options::{MassOptions, RESET, options_panel, with_percent};

const COMMAND: &str = "Inspect.MassProperties";
/// The panel of the report. It is no command: only OK in the first panel opens it.
const REPORT: &str = "Inspect.MassProperties.Report";
const NAME: &str = "Mass Properties";
const AREA: &str = "Surface Area";
const VOLUME: &str = "Volume";
const CENTROID: &str = "Centroid";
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

    fn panel(&self, options: &MassOptions) -> PropertyPanelSpec {
        let rows = self.rows(|kind| options.wants(kind));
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
        if let Err(reason) = self.show_mass_report(&panel) {
            self.status_message = reason;
        }
        true
    }

    fn show_mass_report(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let options = MassOptions::of(panel)?;
        let report = self.mass_report(&options)?;
        if options.makes_point {
            self.add_centroid_point(report.centroid_mm)?;
        }
        self.shell.open_property_panel(report.panel(&options));
        self.status_message = format!("{NAME} of the part");
        Ok(())
    }

    /// The point is one step of the history, thus one undo takes it away.
    fn add_centroid_point(&mut self, centroid_mm: [f64; 3]) -> Result<(), String> {
        let args = CreateWorkPointArgs {
            at: Some(centroid_mm.map(|value| value / 10.0).to_vec()),
            kind: WORK_POINT_POSITION.0.to_string(),
            ..Default::default()
        };
        self.run_wire_change(METHOD_WORK_POINTS_CREATE, &args)
    }

    /// Reset gives the usual options again. `false` when another panel is open.
    pub(super) fn edit_mass_panel(&mut self, field: &str, _: &PanelValue) -> bool {
        if !self.mass_panel_is_open() {
            return false;
        }
        let spec = self.shell.property_panel().active_spec().cloned();
        let next = match field {
            RESET => Some(options_panel()),
            _ => spec.filter(|it| it.command_id == COMMAND).map(with_percent),
        };
        if let Some(panel) = next {
            self.shell.update_property_panel(panel);
        }
        true
    }

    /// The number of the solids, and of all bodies.
    fn counted_bodies(&mut self) -> Result<[usize; 2], String> {
        let bodies = self.listed_bodies()?;
        if bodies.is_empty() {
            return Err(format!("{NAME}: expected a part with a body, got none"));
        }
        let solids = bodies.iter().filter(|body| body.solid).count();
        Ok([solids, bodies.len()])
    }

    fn mass_report(&mut self, options: &MassOptions) -> Result<MassReport, String> {
        let [solids, count] = self.counted_bodies()?;
        let is_closed = solids == count;
        let accuracy = options.accuracy();
        let all = self.model_mass_within(if is_closed { 0.0 } else { WALL_CM }, accuracy)?;
        if options.interior {
            return self.interior_report(all.surface_area_mm2);
        }
        // The wall of a surface must not move the centroid of the solids.
        let massive = match solids {
            0 => all.clone(),
            _ => self.model_mass_within(0.0, accuracy)?,
        };
        Ok(MassReport {
            area_mm2: all.surface_area_mm2,
            volume_mm3: is_closed.then_some(all.volume_mm3),
            centroid_mm: centroid_of(&massive),
        })
    }

    /// The volume and the centroid of the space that the shells enclose.
    fn interior_report(&mut self, area_mm2: f64) -> Result<MassReport, String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or_else(|| format!("{NAME}: expected an open part"))?;
        let evaluated = self.workspace.evaluate_part(document);
        let inside = evaluated.map_err(|cause| cause.to_string())?;
        let inside = inside.shell_interior()?;
        let (volume, centroid) = inside.ok_or_else(|| {
            format!("{NAME}: expected closed shells for the type Shell Interior, got an open one")
        })?;
        Ok(MassReport {
            area_mm2,
            volume_mm3: Some(volume * 1000.0),
            centroid_mm: centroid.map(|value| value * 10.0),
        })
    }
}

fn centroid_of(mass: &MassPropertiesResult) -> [f64; 3] {
    [mass.centroid_x_mm, mass.centroid_y_mm, mass.centroid_z_mm]
}

#[cfg(test)]
#[path = "mass_report_tests.rs"]
mod tests;
