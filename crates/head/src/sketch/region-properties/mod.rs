// SPDX-License-Identifier: GPL-2.0-only
//! What Region Properties holds and how accepted loops read as a result.
use crate::HeadSketchEdit;
use oblikovati_gui::GuiRegionDualUnits;
use oblikovati_martensite::sketch_region::{SketchRegionMeasure, SketchRegionPick};
use oblikovati_model::units::UnitsOfMeasure;
use oblikovati_viewport::ViewportTriangle;

/// Translucent blue shading for selected Region Properties loops.
pub(crate) const REGION_SELECTION_BLUE: [f32; 4] = [30. / 255., 120. / 255., 240. / 255., 0.35];
const MM_PER_INCH: f64 = 25.4;
const LOOP_MATCH_TOL: f64 = 1e-6;
const FILL_NORMAL_OFFSET: f64 = 1e-4;

/// The running dialog on one sketch.
pub(crate) struct SketchRegionState {
    pub edit: HeadSketchEdit,
    pub generation: u64,
    pub loops: Vec<SketchRegionPick>,
    #[cfg_attr(
        not(any(target_os = "linux", target_os = "windows", target_arch = "wasm32")),
        allow(dead_code)
    )]
    pub dual_units: GuiRegionDualUnits,
    #[cfg_attr(
        not(any(target_os = "linux", target_os = "windows", target_arch = "wasm32")),
        allow(dead_code)
    )]
    pub click_to_add_active: bool,
    pub calculated: bool,
    pub results: Vec<String>,
    pub dual_results: Vec<String>,
    pub highlight_triangles: Vec<ViewportTriangle>,
}
impl SketchRegionState {
    /// Clicking an accepted loop again releases it; any change drops an older result.
    pub(crate) fn toggle_loop(&mut self, region: SketchRegionPick) {
        self.calculated = false;
        self.results.clear();
        self.dual_results.clear();
        match self
            .loops
            .iter()
            .position(|known| same_region_measure(&known.measure, &region.measure))
        {
            Some(index) => {
                self.loops.remove(index);
            }
            None => self.loops.push(region),
        }
        self.rebuild_highlight_triangles();
    }
    pub(crate) fn loop_names(&self) -> Vec<String> {
        (1..=self.loops.len())
            .map(|number| format!("Sketch Loop{number}"))
            .collect()
    }
    fn rebuild_highlight_triangles(&mut self) {
        let normal = self.edit.plane.normal();
        let n32 = [normal[0] as f32, normal[1] as f32, normal[2] as f32];
        let mut triangles = Vec::new();
        for picked in &self.loops {
            for tri in &picked.triangles {
                let mut positions = [[0.0_f32; 3]; 3];
                let mut ok = true;
                for (slot, pt) in positions.iter_mut().zip(tri.iter()) {
                    let Ok(model) = self.edit.plane.to_model(*pt) else {
                        ok = false;
                        break;
                    };
                    *slot = [
                        (model[0] + normal[0] * FILL_NORMAL_OFFSET) as f32,
                        (model[1] + normal[1] * FILL_NORMAL_OFFSET) as f32,
                        (model[2] + normal[2] * FILL_NORMAL_OFFSET) as f32,
                    ];
                }
                if ok {
                    triangles.push(ViewportTriangle {
                        positions,
                        normals: Some([n32, n32, n32]),
                        color: REGION_SELECTION_BLUE,
                        face_index: None,
                    });
                }
            }
        }
        self.highlight_triangles = triangles;
    }
}
fn same_region_measure(a: &SketchRegionMeasure, b: &SketchRegionMeasure) -> bool {
    (a.area - b.area).abs() <= LOOP_MATCH_TOL
        && (a.perimeter - b.perimeter).abs() <= LOOP_MATCH_TOL
        && (a.centroid[0] - b.centroid[0]).abs() <= LOOP_MATCH_TOL
        && (a.centroid[1] - b.centroid[1]).abs() <= LOOP_MATCH_TOL
}
/// Primary metric report rows and optional secondary dual-unit rows for selected regions.
pub(crate) fn region_report_sections(
    loops: &[SketchRegionPick],
    units: &UnitsOfMeasure,
    dual_units: GuiRegionDualUnits,
) -> (Vec<String>, Vec<String>) {
    if loops.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let area: f64 = loops.iter().map(|p| p.measure.area).sum();
    let perimeter: f64 = loops.iter().map(|p| p.measure.perimeter).sum();
    if area <= 1e-15 {
        return (Vec::new(), Vec::new());
    }
    let cx = loops
        .iter()
        .map(|p| p.measure.area * p.measure.centroid[0])
        .sum::<f64>()
        / area;
    let cy = loops
        .iter()
        .map(|p| p.measure.area * p.measure.centroid[1])
        .sum::<f64>()
        / area;
    let mut ixx = 0.0_f64;
    let mut iyy = 0.0_f64;
    let mut ixy = 0.0_f64;
    for p in loops {
        let dx = p.measure.centroid[0] - cx;
        let dy = p.measure.centroid[1] - cy;
        ixx += p.inertia[0] + p.measure.area * dy * dy;
        iyy += p.inertia[1] + p.measure.area * dx * dx;
        ixy += p.inertia[2] + p.measure.area * dx * dy;
    }
    let avg = 0.5 * (ixx + iyy);
    let radius = (0.5 * (ixx - iyy)).hypot(ixy);
    let i1 = (avg + radius).max(0.0);
    let i2 = (avg - radius).max(0.0);
    let r1 = (i1 / area).sqrt();
    let r2 = (i2 / area).sqrt();
    let mm = 10. * units.working_scale();
    let format_rows = |scale: f64, unit: &str| {
        vec![
            format!("Area {:.3} {unit}^2", area * scale * scale),
            format!("Perimeter {:.3} {unit}", perimeter * scale),
            format!("Centroid X {:.3} Y {:.3} {unit}", cx * scale, cy * scale),
            format!("Radius of Gyration R1 {:.3} {unit}", r1 * scale),
            format!("Radius of Gyration R2 {:.3} {unit}", r2 * scale),
        ]
    };
    let primary = format_rows(mm, "mm");
    let secondary = match dual_units {
        GuiRegionDualUnits::None => Vec::new(),
        GuiRegionDualUnits::Inch => format_rows(mm / MM_PER_INCH, "in"),
    };
    (primary, secondary)
}

#[cfg(test)]
#[path = "../../../tests/sketch/region-properties/rows.rs"]
mod tests;
