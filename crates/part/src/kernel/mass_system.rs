// SPDX-License-Identifier: GPL-2.0-only
//! Compose bodies of different density and lumped masses into one mass system (g, cm, g·cm²).
use super::analytic_body::{
    AnalyticBodyProperties, centroidal_gprops, certify_eigenpair, inertia_integrals,
    principal_integrals,
};
use martensite_tkgeombase::gprop::GProps;

// tol:numerical — rounding of stored row-major placements, never model incidence.
const RIGID_PLACEMENT_ERROR: f64 = 1.0e-9;

/// One mass with its inertia about its own centroid, in grams and centimetres.
/// The inertia is the tensor itself, so the products of inertia are negative integrals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassItem {
    pub mass: f64,
    pub volume: f64,
    pub area: f64,
    pub centroid: [f64; 3],
    pub inertia: [[f64; 3]; 3],
}

/// The composed mass with its principal moments and axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MassSystem {
    pub total: MassItem,
    pub principal_moments: [f64; 3],
    pub principal_axes: [[f64; 3]; 3],
}

impl MassItem {
    /// Give a body its density in g/cm³. Example: `MassItem::from_body(&props, 7.85)`.
    pub fn from_body(props: &AnalyticBodyProperties, density: f64) -> Self {
        Self {
            mass: props.geometry.volume * density,
            volume: props.geometry.volume,
            area: props.area,
            centroid: props.geometry.centroid,
            inertia: props.inertia.map(|row| row.map(|v| v * density)),
        }
    }

    /// Move the mass by a rigid row-major placement; a reflection is also rigid.
    /// Example: `item.placed(&world)?` for an occurrence.
    pub fn placed(&self, matrix: &[f64; 16]) -> Result<Self, String> {
        let rotation: [[f64; 3]; 3] =
            std::array::from_fn(|r| std::array::from_fn(|c| matrix[r * 4 + c]));
        require_rigid(&rotation)?;
        let turned = multiply(&rotation, &self.inertia);
        Ok(Self {
            centroid: std::array::from_fn(|r| {
                dot(&rotation[r], &self.centroid) + matrix[r * 4 + 3]
            }),
            // R · I · Rᵀ
            inertia: std::array::from_fn(|r| {
                std::array::from_fn(|c| dot(&turned[r], &rotation[c]))
            }),
            ..*self
        })
    }

    fn as_gprops(&self) -> GProps {
        centroidal_gprops(self.mass, self.centroid, self.inertia)
    }
}

/// Compose `items` about their combined centroid with the parallel-axis theorem.
/// `None` means that no item has mass. Example: `compose_mass_system(&items)?`.
pub fn compose_mass_system(items: &[MassItem]) -> Result<Option<MassSystem>, String> {
    let mut props = GProps::new();
    for item in items.iter().filter(|item| item.mass != 0.0) {
        props.add(&item.as_gprops(), 1.0).map_err(|cause| {
            format!("mass item {item:?}: expected composable integrals: {cause}")
        })?;
    }
    if props.mass() == 0.0 {
        return Ok(None);
    }
    let centroid = props.centre_of_mass();
    let total = MassItem {
        mass: props.mass(),
        volume: items.iter().map(|item| item.volume).sum(),
        area: items.iter().map(|item| item.area).sum(),
        centroid: [centroid.x(), centroid.y(), centroid.z()],
        inertia: inertia_integrals(&props)?,
    };
    let (principal_moments, principal_axes) = principal_integrals(&props)?;
    for (moment, axis) in principal_moments.iter().zip(principal_axes) {
        certify_eigenpair(total.inertia, *moment, axis)?;
    }
    Ok(Some(MassSystem {
        total,
        principal_moments,
        principal_axes,
    }))
}

fn require_rigid(rotation: &[[f64; 3]; 3]) -> Result<(), String> {
    for (row, col) in [(0, 0), (1, 1), (2, 2), (0, 1), (0, 2), (1, 2)] {
        let expected = if row == col { 1.0 } else { 0.0 };
        let error = (dot(&rotation[row], &rotation[col]) - expected).abs();
        if error.is_nan() || error > RIGID_PLACEMENT_ERROR {
            return Err(format!(
                "mass placement {rotation:?}: expected orthonormal rows within {RIGID_PLACEMENT_ERROR}"
            ));
        }
    }
    Ok(())
}

fn multiply(a: &[[f64; 3]; 3], b: &[[f64; 3]; 3]) -> [[f64; 3]; 3] {
    std::array::from_fn(|r| std::array::from_fn(|c| (0..3).map(|k| a[r][k] * b[k][c]).sum()))
}

fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point_mass(mass: f64, centroid: [f64; 3]) -> MassItem {
        MassItem {
            mass,
            volume: 0.0,
            area: 0.0,
            centroid,
            inertia: [[0.0; 3]; 3],
        }
    }

    #[test]
    fn two_point_masses_have_the_reduced_mass_inertia_and_one_zero_moment() {
        let items = [point_mass(1.0, [0.0; 3]), point_mass(3.0, [4.0, 0.0, 0.0])];
        let system = compose_mass_system(&items).unwrap().unwrap();
        assert_eq!(system.total.mass, 4.0);
        assert!((system.total.centroid[0] - 3.0).abs() < 1e-12);
        // Reduced mass 3/4 at distance 4 gives 12 across the line and 0 along it.
        assert!((system.total.inertia[1][1] - 12.0).abs() < 1e-12);
        assert!(system.principal_moments[0].abs() < 1e-12);
    }

    #[test]
    fn one_point_mass_is_valid_and_no_mass_is_none() {
        let system = compose_mass_system(&[point_mass(2.0, [1.0, 2.0, 3.0])]);
        assert_eq!(system.unwrap().unwrap().principal_moments, [0.0; 3]);
        let nothing = compose_mass_system(&[point_mass(0.0, [1.0; 3])]);
        assert!(nothing.unwrap().is_none());
    }

    #[test]
    fn placement_turns_the_tensor_and_refuses_a_scale() {
        let mut item = point_mass(1.0, [1.0, 0.0, 0.0]);
        item.inertia = [[1.0, 0.5, 0.0], [0.5, 2.0, 0.0], [0.0, 0.0, 3.0]];
        let quarter_turn = [
            0.0, -1.0, 0.0, 5.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ];
        let placed = item.placed(&quarter_turn).unwrap();
        assert_eq!(placed.centroid, [5.0, 1.0, 0.0]);
        let expected = [[2.0, -0.5, 0.0], [-0.5, 1.0, 0.0], [0.0, 0.0, 3.0]];
        assert_eq!(placed.inertia, expected);
        let mut scaled = quarter_turn;
        scaled[10] = 2.0;
        assert!(item.placed(&scaled).unwrap_err().contains("orthonormal"));
    }
}
