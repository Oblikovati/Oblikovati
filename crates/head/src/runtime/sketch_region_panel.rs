// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Region Properties: the picked loops, the second unit, and the report (#4430).

use super::DesktopRuntime;
use oblikovati_api::wire::RegionPropertiesResult;
use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SketchOverlaySampler,
    SketchRenderPlane,
};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

pub(super) const REGION_PROPERTIES: &str = "Sketch.RegionProperties";
const DUAL_UNITS: &str = "dual_units";
const NO_UNIT: &str = "None";
/// The names of the second units, and their symbols.
const UNITS: [(&str, &str); 5] = [
    ("Inch", "in"),
    ("Foot", "ft"),
    ("Millimeter", "mm"),
    ("Centimeter", "cm"),
    ("Meter", "m"),
];

/// The sizes of a loop and the lines of its outline, in centimeters.
type PickedSketchRegion = (RegionPropertiesResult, Vec<[[f64; 2]; 2]>);

/// The state of the open Region Properties panel.
#[derive(Default)]
pub(super) struct RegionSelection {
    loops: Vec<PickedSketchRegion>,
    /// The symbol of the second unit.
    dual: Option<&'static str>,
    /// The user pressed Calculate for these loops.
    calculated: bool,
}

impl RegionSelection {
    /// A loop that is already in the list stays there one time.
    fn add(&mut self, picked: PickedSketchRegion) {
        if !self.loops.contains(&picked) {
            self.loops.push(picked);
            self.calculated = false;
        }
    }

    pub(super) fn count(&self) -> usize {
        self.loops.len()
    }

    fn measures(&self) -> Vec<RegionPropertiesResult> {
        self.loops
            .iter()
            .map(|(region, _)| region.clone())
            .collect()
    }

    fn selections(&self) -> PanelSection {
        let rows = (1..=self.loops.len()).map(|number| {
            let id = format!("loop{number}");
            note(id, format!("Sketch Loop{number}"))
        });
        let mut controls: Vec<PanelControlSpec> = rows.collect();
        controls.push(note("add".into(), "Click to add".into()));
        section("selections", "Selections", controls)
    }

    fn unit_choice(&self) -> PanelControlSpec {
        let named = UNITS.iter().find(|(_, symbol)| Some(*symbol) == self.dual);
        let names = UNITS.iter().map(|(name, _)| (*name).to_owned());
        PanelControlSpec::EnumChoice {
            id: DUAL_UNITS.into(),
            label: "Dual Units".into(),
            options: std::iter::once(NO_UNIT.to_owned()).chain(names).collect(),
            selected: named.map_or(NO_UNIT, |(name, _)| name).into(),
            radio: false,
        }
    }
}

fn note(id: String, text: String) -> PanelControlSpec {
    PanelControlSpec::Note { id, text }
}

fn section(id: &str, title: &str, controls: Vec<PanelControlSpec>) -> PanelSection {
    PanelSection {
        id: id.into(),
        title: title.into(),
        collapsed: false,
        controls,
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The panel shows the loops and the report. Done closes it, because it changes nothing.
    pub(super) fn refine_region_properties_panel(&self, spec: &mut PropertyPanelSpec) {
        if spec.command_id != REGION_PROPERTIES {
            return;
        }
        let state = &self.frame.sketch_input.regions;
        let calculate = PanelControlSpec::Button {
            id: "calculate".into(),
            label: "Calculate".into(),
            enabled: state.count() > 0,
        };
        let choices = vec![state.unit_choice(), calculate];
        spec.sections = vec![state.selections(), section("units", "Units", choices)];
        spec.sections.extend(self.region_report_sections());
        spec.list_fields.insert(DUAL_UNITS.into());
        spec.actions.can_apply = false;
        spec.actions.can_ok = false;
        spec.actions.cancel_label = "Done";
    }

    fn region_report_sections(&self) -> Vec<PanelSection> {
        let state = &self.frame.sketch_input.regions;
        if !state.calculated {
            return Vec::new();
        }
        let measures = state.measures();
        let report = |id: &str, title: &str, unit| {
            let lines = self.workspace.sketch_regions_report(&measures, unit);
            let lines = lines.into_iter().enumerate();
            let rows = lines.map(|(row, text)| note(format!("{id}{row}"), text));
            section(id, title, rows.collect())
        };
        let own = report("report", "Properties relative to Sketch Origin", None);
        let dual = state
            .dual
            .map(|unit| report("dual", "Dual units", Some(unit)));
        std::iter::once(own).chain(dual).collect()
    }

    pub(super) fn pick_region_loop_at(&mut self, point: [f64; 2], radius: f64) {
        if let Some(picked) = self.workspace.pick_sketch_region(point, radius) {
            self.frame.sketch_input.regions.add(picked);
            self.show_sketch_tool_panel();
        }
    }

    /// Calculate and Dual Units; false for each other field, or when a different tool is active.
    pub(super) fn use_region_field(&mut self, field: &str, value: &PanelValue) -> bool {
        if self.active_sketch_tool().as_deref() != Some(REGION_PROPERTIES) {
            return false;
        }
        let state = &mut self.frame.sketch_input.regions;
        match (field, value) {
            ("calculate", PanelValue::Toggle(true)) => state.calculated = state.count() > 0,
            (DUAL_UNITS, PanelValue::Choice(name)) => {
                let named = UNITS.iter().find(|(unit, _)| unit == name);
                state.dual = named.map(|(_, symbol)| *symbol);
            }
            _ => return false,
        }
        self.show_sketch_tool_panel();
        true
    }

    /// The loops stay in the view only while the command is active: Done takes the shade away.
    pub(super) fn end_region_selection_with_tool(&mut self) {
        let is_active = self.active_sketch_tool().as_deref() == Some(REGION_PROPERTIES);
        if !is_active && self.frame.sketch_input.regions.count() > 0 {
            self.frame.sketch_input.regions = RegionSelection::default();
        }
    }

    /// The strokes at the pointer, with a shade in each loop of the list.
    pub(super) fn shade_region_loops(
        &self,
        strokes: Arc<dyn SketchOverlaySampler>,
        plane: SketchRenderPlane,
    ) -> Arc<dyn SketchOverlaySampler> {
        let loops = self.frame.sketch_input.regions.loops.iter();
        let outlines: Vec<&[[[f64; 2]; 2]]> = loops.map(|(_, outline)| &outline[..]).collect();
        self.workspace
            .shade_sketch_regions(strokes, plane, &outlines)
    }
}
