// SPDX-License-Identifier: GPL-2.0-only
//! Pure assembly Component Pattern rules: rectangular/circular transforms, element naming, and recipes.
use oblikovati_api::types::Matrix;

/// Default rectangular spacing in millimeters.
pub const DEFAULT_RECTANGULAR_SPACING_MM: f64 = 2.0;
/// Default rectangular column/row count when creating a new pattern.
pub const DEFAULT_RECTANGULAR_COUNT: u32 = 2;
/// Default circular instance count.
pub const DEFAULT_CIRCULAR_COUNT: u32 = 4;
/// Default circular angle in degrees.
pub const DEFAULT_CIRCULAR_ANGLE_DEG: f64 = 90.0;

/// Origin axis options supported by Assembly Component Pattern.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AssemblyPatternAxis {
    X,
    Y,
    Z,
}

impl AssemblyPatternAxis {
    /// Human-readable axis label matching the model browser Origin branch.
    /// Example: `assert_eq!(AssemblyPatternAxis::X.label(), "X Axis")`.
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X Axis",
            Self::Y => "Y Axis",
            Self::Z => "Z Axis",
        }
    }

    /// Zero-based row index inside `ORIGIN_ROWS` (`YZ`, `XZ`, `XY`, `X`, `Y`, `Z`, `Center`).
    /// Example: `assert_eq!(AssemblyPatternAxis::X.origin_row_index(), 3)`.
    pub fn origin_row_index(self) -> usize {
        match self {
            Self::X => 3,
            Self::Y => 4,
            Self::Z => 5,
        }
    }

    /// Unit direction vector in assembly coordinates.
    /// Example: `assert_eq!(AssemblyPatternAxis::Z.unit_vector(), [0.0, 0.0, 1.0])`.
    pub fn unit_vector(self) -> [f64; 3] {
        match self {
            Self::X => [1.0, 0.0, 0.0],
            Self::Y => [0.0, 1.0, 0.0],
            Self::Z => [0.0, 0.0, 1.0],
        }
    }
}

/// Pattern-mode tabs in the Pattern Component dialog.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AssemblyPatternMode {
    #[default]
    Associative,
    Rectangular,
    Circular,
}

/// Angular positioning method for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AssemblyCircularPositioning {
    #[default]
    Incremental,
    Fitted,
}

/// Component orientation mode for circular component patterns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AssemblyCircularOrientation {
    #[default]
    Rotational,
    Fixed,
}

/// One numbered element beneath an assembly component pattern node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssemblyPatternElement {
    /// 1-based element number (`Element:1`, `Element:2`, ...).
    pub index: usize,
    /// Occurrence owned by this element (e.g. `LayoutComponent:2`).
    pub occurrence_name: String,
    /// Whether this element is currently suppressed.
    pub suppressed: bool,
    /// Whether this element has been made independent and detached to the assembly root.
    pub independent: bool,
}

/// Authored assembly component pattern recipe owned by an assembly session.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyPatternRecipe {
    pub id: u64,
    pub name: String,
    pub mode: AssemblyPatternMode,
    pub seed_occurrence: String,
    pub component: String,
    pub column_axis: Option<AssemblyPatternAxis>,
    pub column_count: u32,
    pub column_spacing_mm: f64,
    pub column_reversed: bool,
    pub row_axis: Option<AssemblyPatternAxis>,
    pub row_count: u32,
    pub row_spacing_mm: f64,
    pub row_reversed: bool,
    pub circular_axis: Option<AssemblyPatternAxis>,
    pub circular_count: u32,
    pub circular_angle_deg: f64,
    pub circular_reversed: bool,
    pub circular_positioning: AssemblyCircularPositioning,
    pub circular_orientation: AssemblyCircularOrientation,
    pub circular_radius_point: Option<String>,
    pub elements: Vec<AssemblyPatternElement>,
}

/// Compute the next assembly component pattern node name (`Component Pattern <N>:1`).
/// Example: `assert_eq!(next_pattern_name(&[]), "Component Pattern 1:1")`.
pub fn next_pattern_name(existing: &[&str]) -> String {
    let max_index = existing
        .iter()
        .filter_map(|name| name.strip_prefix("Component Pattern "))
        .filter_map(|rest| rest.split(':').next())
        .filter_map(|num| num.parse::<u32>().ok())
        .max()
        .unwrap_or(0);
    format!("Component Pattern {}:1", max_index.saturating_add(1))
}

/// Compute total element count for a rectangular pattern.
/// Example: `assert_eq!(rectangular_element_count(3, Some(AssemblyPatternAxis::Y), 2), 6)`.
pub fn rectangular_element_count(
    column_count: u32,
    row_axis: Option<AssemblyPatternAxis>,
    row_count: u32,
) -> usize {
    let cols = column_count.max(1) as usize;
    let rows = if row_axis.is_some() {
        row_count.max(1) as usize
    } else {
        1
    };
    cols.saturating_mul(rows)
}

/// Compute the placement matrix for a rectangular pattern instance `(col_idx, row_idx)`.
/// Example: `let m = rectangular_instance_transform(&id, AssemblyPatternAxis::X, 1, 2.0, false, None, 0, 2.0, false)`.
#[allow(clippy::too_many_arguments)]
pub fn rectangular_instance_transform(
    seed: &Matrix,
    column_axis: AssemblyPatternAxis,
    col_idx: u32,
    column_spacing_mm: f64,
    column_reversed: bool,
    row_axis: Option<AssemblyPatternAxis>,
    row_idx: u32,
    row_spacing_mm: f64,
    row_reversed: bool,
) -> Matrix {
    let col_sign = if column_reversed { -1.0 } else { 1.0 };
    let col_vec = column_axis.unit_vector();
    let col_dist = f64::from(col_idx) * column_spacing_mm * col_sign;
    let mut dx = col_vec[0] * col_dist;
    let mut dy = col_vec[1] * col_dist;
    let mut dz = col_vec[2] * col_dist;
    if let Some(axis) = row_axis {
        let row_sign = if row_reversed { -1.0 } else { 1.0 };
        let row_vec = axis.unit_vector();
        let row_dist = f64::from(row_idx) * row_spacing_mm * row_sign;
        dx += row_vec[0] * row_dist;
        dy += row_vec[1] * row_dist;
        dz += row_vec[2] * row_dist;
    }
    let mut cells = seed.cells;
    cells[3] += dx;
    cells[7] += dy;
    cells[11] += dz;
    Matrix { cells }
}

/// Compute the step angle in degrees for a circular pattern.
/// Example: `assert_eq!(circular_step_angle_deg(4, 90.0, AssemblyCircularPositioning::Fitted), 30.0)`.
pub fn circular_step_angle_deg(
    count: u32,
    angle_deg: f64,
    positioning: AssemblyCircularPositioning,
) -> f64 {
    match positioning {
        AssemblyCircularPositioning::Incremental => angle_deg,
        AssemblyCircularPositioning::Fitted => {
            if count <= 1 {
                0.0
            } else {
                angle_deg / f64::from(count - 1)
            }
        }
    }
}

/// Compute the placement matrix for circular pattern instance `index` (`0..count`).
/// Example: `let m = circular_instance_transform(&id, AssemblyPatternAxis::Z, 1, 4, 90.0, false, AssemblyCircularPositioning::Incremental, AssemblyCircularOrientation::Rotational)`.
#[allow(clippy::too_many_arguments)]
pub fn circular_instance_transform(
    seed: &Matrix,
    axis: AssemblyPatternAxis,
    index: u32,
    count: u32,
    angle_deg: f64,
    reversed: bool,
    positioning: AssemblyCircularPositioning,
    orientation: AssemblyCircularOrientation,
) -> Matrix {
    let step_deg = circular_step_angle_deg(count, angle_deg, positioning);
    let sign = if reversed { -1.0 } else { 1.0 };
    let theta = (f64::from(index) * step_deg * sign).to_radians();
    let (s, c) = theta.sin_cos();
    let rot = match axis {
        AssemblyPatternAxis::X => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        AssemblyPatternAxis::Y => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        AssemblyPatternAxis::Z => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    };
    let m = seed.cells;
    let tx = rot[0][0] * m[3] + rot[0][1] * m[7] + rot[0][2] * m[11];
    let ty = rot[1][0] * m[3] + rot[1][1] * m[7] + rot[1][2] * m[11];
    let tz = rot[2][0] * m[3] + rot[2][1] * m[7] + rot[2][2] * m[11];
    if orientation == AssemblyCircularOrientation::Fixed {
        let mut cells = m;
        cells[3] = tx;
        cells[7] = ty;
        cells[11] = tz;
        return Matrix { cells };
    }
    let mut cells = [0.0; 16];
    for r in 0..3 {
        for col in 0..3 {
            cells[r * 4 + col] =
                rot[r][0] * m[col] + rot[r][1] * m[4 + col] + rot[r][2] * m[8 + col];
        }
    }
    cells[3] = tx;
    cells[7] = ty;
    cells[11] = tz;
    cells[15] = 1.0;
    Matrix { cells }
}

/// Compute every placement matrix for a rectangular pattern in row-major order.
/// Example: `rectangular_transforms(&seed, AssemblyPatternAxis::X, 2, 2.0, false, None, 1, 2.0, false)`.
#[allow(clippy::too_many_arguments)]
pub fn rectangular_transforms(
    seed: &Matrix,
    column_axis: AssemblyPatternAxis,
    column_count: u32,
    column_spacing_mm: f64,
    column_reversed: bool,
    row_axis: Option<AssemblyPatternAxis>,
    row_count: u32,
    row_spacing_mm: f64,
    row_reversed: bool,
) -> Vec<Matrix> {
    let cols = column_count.max(1);
    let rows = if row_axis.is_some() {
        row_count.max(1)
    } else {
        1
    };
    let mut out = Vec::with_capacity(rectangular_element_count(cols, row_axis, rows));
    for r in 0..rows {
        for c in 0..cols {
            out.push(rectangular_instance_transform(
                seed,
                column_axis,
                c,
                column_spacing_mm,
                column_reversed,
                row_axis,
                r,
                row_spacing_mm,
                row_reversed,
            ));
        }
    }
    out
}

/// Compute every placement matrix for a circular pattern in index order.
/// Example: `circular_transforms(&seed, AssemblyPatternAxis::Z, 4, 90.0, false, AssemblyCircularPositioning::Fitted, AssemblyCircularOrientation::Rotational)`.
#[allow(clippy::too_many_arguments)]
pub fn circular_transforms(
    seed: &Matrix,
    axis: AssemblyPatternAxis,
    count: u32,
    angle_deg: f64,
    reversed: bool,
    positioning: AssemblyCircularPositioning,
    orientation: AssemblyCircularOrientation,
) -> Vec<Matrix> {
    let total = count.max(1);
    (0..total)
        .map(|idx| {
            circular_instance_transform(
                seed,
                axis,
                idx,
                total,
                angle_deg,
                reversed,
                positioning,
                orientation,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn translation(x: f64, y: f64, z: f64) -> Matrix {
        Matrix {
            cells: [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z, 0., 0., 0., 1.],
        }
    }

    #[test]
    fn pattern_names_increment_cleanly() {
        assert_eq!(next_pattern_name(&[]), "Component Pattern 1:1");
        assert_eq!(
            next_pattern_name(&["Component Pattern 1:1"]),
            "Component Pattern 2:1"
        );
    }

    #[test]
    fn rectangular_transform_offsets_along_column_and_row() {
        let seed = translation(10.0, 0.0, 0.0);
        let placed = rectangular_instance_transform(
            &seed,
            AssemblyPatternAxis::X,
            2,
            2.0,
            false,
            Some(AssemblyPatternAxis::Y),
            1,
            3.0,
            false,
        );
        assert!((placed.cells[3] - 14.0).abs() < 1e-9);
        assert!((placed.cells[7] - 3.0).abs() < 1e-9);
        assert!((placed.cells[11]).abs() < 1e-9);
    }

    #[test]
    fn rectangular_count_ignores_row_without_axis() {
        assert_eq!(rectangular_element_count(3, None, 4), 3);
        assert_eq!(
            rectangular_element_count(3, Some(AssemblyPatternAxis::Y), 2),
            6
        );
    }

    #[test]
    fn circular_fitted_and_incremental_transforms() {
        assert!(
            (circular_step_angle_deg(4, 90.0, AssemblyCircularPositioning::Fitted) - 30.0).abs()
                < 1e-9
        );
        let seed = translation(10.0, 0.0, 0.0);
        let placed = circular_instance_transform(
            &seed,
            AssemblyPatternAxis::Z,
            1,
            4,
            90.0,
            false,
            AssemblyCircularPositioning::Incremental,
            AssemblyCircularOrientation::Rotational,
        );
        assert!(placed.cells[3].abs() < 1e-9);
        assert!((placed.cells[7] - 10.0).abs() < 1e-9);
    }
}
