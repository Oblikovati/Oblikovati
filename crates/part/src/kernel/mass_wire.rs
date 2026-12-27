// SPDX-License-Identifier: GPL-2.0-only
//! Mass results in the units of the API: millimetres, grams, and g·mm².
use super::{
    analytic_body::AnalyticBodyProperties,
    mass_system::{MassItem, MassSystem, compose_mass_system},
};
use oblikovati_api::wire::{MassOverride, MassPropertiesResult};

impl AnalyticBodyProperties {
    /// Give the body its density in g/cm³. Example: `props.mass_properties(7.85)?` for steel.
    pub fn mass_properties(&self, density: f64) -> Result<MassPropertiesResult, String> {
        let system = MassSystem {
            total: MassItem::from_body(self, density),
            principal_moments: self.principal_moments.map(|v| v * density),
            principal_axes: self.principal_axes,
        };
        wire_result(&system, density)
    }
}

/// The placed bodies and lumped masses of an assembly.
///
/// # Example
/// ```
/// let rollup = oblikovati_part::MassRollup::default();
/// assert_eq!(rollup.result().unwrap().mass_g, 0.0);
/// ```
#[derive(Clone, Debug, Default)]
pub struct MassRollup {
    items: Vec<MassItem>,
}

impl MassRollup {
    /// Add a body with a density (g/cm³) at the row-major placement `world`.
    /// Example: `rollup.add_body(&props, 7.85, &world)?`.
    pub fn add_body(
        &mut self,
        props: &AnalyticBodyProperties,
        density: f64,
        world: &[f64; 16],
    ) -> Result<(), String> {
        let item = MassItem::from_body(props, density).placed(world)?;
        self.items.push(item);
        Ok(())
    }

    /// Add an override, whose values are in the component frame, at the placement `world`.
    /// Example: `rollup.add_override(&motor, &world)?` for a purchased component.
    pub fn add_override(&mut self, item: &MassOverride, world: &[f64; 16]) -> Result<(), String> {
        self.items.push(lumped_mass(item).placed(world)?);
        Ok(())
    }

    /// Compose all items; the density is the mean of the solids. No mass gives a zero result.
    /// Example: `rollup.result()?.mass_g`.
    pub fn result(&self) -> Result<MassPropertiesResult, String> {
        let Some(system) = compose_mass_system(&self.items)? else {
            return Ok(MassPropertiesResult::default());
        };
        let MassItem { mass, volume, .. } = system.total;
        wire_result(&system, if volume > 0.0 { mass / volume } else { 0.0 })
    }
}

fn lumped_mass(item: &MassOverride) -> MassItem {
    let [xx, yy, zz, xy, yz, zx] = item.inertia_gmm2.map(|v| v / 100.0);
    MassItem {
        mass: item.mass_g,
        volume: 0.0,
        area: 0.0,
        centroid: item.centroid_mm.map(|v| v / 10.0),
        inertia: [[xx, xy, zx], [xy, yy, yz], [zx, yz, zz]],
    }
}

fn wire_result(system: &MassSystem, density: f64) -> Result<MassPropertiesResult, String> {
    let mut result = MassPropertiesResult {
        volume_mm3: system.total.volume * 1000.0,
        surface_area_mm2: system.total.area * 100.0,
        mass_g: system.total.mass,
        density_g_cm3: density,
        principal_moments_gmm2: system.principal_moments.map(|v| v * 100.0),
        principal_axes: system.principal_axes,
        ..MassPropertiesResult::default()
    };
    assign_centroid_and_inertia(&mut result, &system.total);
    require_finite(result)
}

fn assign_centroid_and_inertia(result: &mut MassPropertiesResult, total: &MassItem) {
    let [cx, cy, cz] = total.centroid.map(|v| v * 10.0);
    let t = total.inertia.map(|row| row.map(|v| v * 100.0));
    result.centroid_x_mm = cx;
    result.centroid_y_mm = cy;
    result.centroid_z_mm = cz;
    result.inertia_xx_gmm2 = t[0][0];
    result.inertia_yy_gmm2 = t[1][1];
    result.inertia_zz_gmm2 = t[2][2];
    result.inertia_xy_gmm2 = t[0][1];
    result.inertia_yz_gmm2 = t[1][2];
    result.inertia_zx_gmm2 = t[2][0];
}

fn require_finite(result: MassPropertiesResult) -> Result<MassPropertiesResult, String> {
    let r = &result;
    let scalars = [r.volume_mm3, r.surface_area_mm2, r.mass_g, r.density_g_cm3];
    let centroid = [r.centroid_x_mm, r.centroid_y_mm, r.centroid_z_mm];
    let moments = [r.inertia_xx_gmm2, r.inertia_yy_gmm2, r.inertia_zz_gmm2];
    let products = [r.inertia_xy_gmm2, r.inertia_yz_gmm2, r.inertia_zx_gmm2];
    let tensors = [centroid, moments, products, r.principal_moments_gmm2];
    if scalars
        .iter()
        .chain(tensors.iter().flatten())
        .all(|v| v.is_finite())
    {
        return Ok(result);
    }
    Err(format!(
        "converted body properties {r:?}: expected finite API units"
    ))
}
