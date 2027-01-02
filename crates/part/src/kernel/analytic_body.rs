// SPDX-License-Identifier: GPL-2.0-only
use super::prism_types::{ReleaseProbeProperties, require_finite_result};
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;
// tol:numerical — ADR-0022 bounds eigensolver error, never model incidence.
const PRINCIPAL_RELATIVE_ERROR: f64 = 128. * f64::EPSILON;
/// Analytic B-rep integrals in working units, with unit-density centroidal inertia.
#[derive(Clone, Debug, PartialEq)]
pub struct AnalyticBodyProperties {
    pub geometry: ReleaseProbeProperties,
    pub area: f64,
    pub inertia: [[f64; 3]; 3],
    pub principal_moments: [f64; 3],
    pub principal_axes: [[f64; 3]; 3],
}
/// Compute analytic volume integrals (`GProps`) for a B-rep `shape`.
pub fn volume_integrals(shape: &Shape, context: &str) -> Result<GProps, String> {
    super::checked_shape::volume_properties(shape, context).map_err(|cause| cause.to_string())
}
/// Extract finite volume and centroid properties from volume `GProps`.
pub fn geometry_integrals(
    properties: &GProps,
    context: &str,
) -> Result<ReleaseProbeProperties, String> {
    let centroid = properties.centre_of_mass();
    let result = ReleaseProbeProperties {
        volume: properties.mass(),
        centroid: [centroid.x(), centroid.y(), centroid.z()],
    };
    require_finite_result(&result, context)?;
    Ok(result)
}
/// Integrate a single solid B-rep body into certified analytic volume, area, and inertia properties.
pub fn integrate_body(shape: &Shape) -> Result<AnalyticBodyProperties, String> {
    integrate_nonempty(shape, std::iter::empty())
}
fn completed_integrals(volume: &GProps, area: f64) -> Result<AnalyticBodyProperties, String> {
    let (principal_moments, principal_axes) = principal_integrals(volume)?;
    let result = AnalyticBodyProperties {
        geometry: geometry_integrals(volume, "body properties")?,
        area,
        inertia: inertia_integrals(volume)?,
        principal_moments,
        principal_axes,
    };
    certify_integrals(&result)?;
    Ok(result)
}
pub(super) fn inertia_integrals(properties: &GProps) -> Result<[[f64; 3]; 3], String> {
    let matrix = properties.matrix_of_inertia();
    let mut rows = [[0.; 3]; 3];
    for (row, row_index) in rows.iter_mut().zip(1..=3) {
        for (value, column_index) in row.iter_mut().zip(1..=3) {
            *value = matrix
                .value(row_index, column_index)
                .map_err(|cause| cause.to_string())?;
        }
    }
    Ok(rows)
}
pub(super) fn principal_integrals(
    properties: &GProps,
) -> Result<([f64; 3], [[f64; 3]; 3]), String> {
    let pairs = sorted_principal_pairs(properties)?;
    Ok((
        std::array::from_fn(|i| pairs[i].1),
        std::array::from_fn(|i| pairs[i].0),
    ))
}

fn sorted_principal_pairs(properties: &GProps) -> Result<Vec<([f64; 3], f64)>, String> {
    let p = properties
        .principal_properties()
        .map_err(|c| c.to_string())?;
    let (x, y, z) = p.moments();
    let axes = [
        p.first_axis_of_inertia(),
        p.second_axis_of_inertia(),
        p.third_axis_of_inertia(),
    ];
    let mut pairs: Vec<_> = axes
        .map(|a| canonical_axis([a.x(), a.y(), a.z()]))
        .into_iter()
        .zip([x, y, z])
        .collect();
    pairs.sort_by(cmp_principal_pair);
    Ok(pairs)
}

fn cmp_principal_pair(a: &([f64; 3], f64), b: &([f64; 3], f64)) -> std::cmp::Ordering {
    a.1.total_cmp(&b.1).then_with(|| {
        a.0.iter()
            .zip(b.0)
            .map(|(x, y)| x.total_cmp(&y))
            .find(|o| !o.is_eq())
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}
fn canonical_axis(mut axis: [f64; 3]) -> [f64; 3] {
    let pivot = (0..3)
        .max_by(|&a, &b| {
            axis[a]
                .abs()
                .total_cmp(&axis[b].abs())
                .then_with(|| b.cmp(&a))
        })
        .expect("three coordinates");
    let sign = if axis[pivot].is_sign_negative() {
        -1.
    } else {
        1.
    };
    for value in &mut axis {
        *value = if *value == 0. { 0. } else { *value * sign };
    }
    axis
}
fn certify_integrals(p: &AnalyticBodyProperties) -> Result<(), String> {
    let mut all = p
        .inertia
        .iter()
        .flatten()
        .chain(&p.principal_moments)
        .chain(p.principal_axes.iter().flatten());
    if p.geometry.volume <= 0. || !p.area.is_finite() || p.area <= 0. || all.any(|v| !v.is_finite())
    {
        return Err(format!(
            "body properties {p:?}: expected finite positive solid integrals"
        ));
    }
    for (m, axis) in p.principal_moments.iter().zip(p.principal_axes) {
        certify_principal(p.inertia, *m, axis)?;
    }
    certify_orthogonal(p.principal_axes)
}
fn certify_principal(inertia: [[f64; 3]; 3], moment: f64, axis: [f64; 3]) -> Result<(), String> {
    if moment <= 0. {
        return Err(format!(
            "principal moment {moment}: expected a positive moment of a solid body"
        ));
    }
    certify_eigenpair(inertia, moment, axis)
}

/// Certify one eigenpair; a point mass or a line of point masses may have a zero moment.
pub(super) fn certify_eigenpair(
    inertia: [[f64; 3]; 3],
    moment: f64,
    axis: [f64; 3],
) -> Result<(), String> {
    let (rel, scale, res) = eigenpair_residual(inertia, moment, axis);
    let norm: f64 = axis.iter().map(|v| v * v).sum();
    if moment < -rel * scale || (norm - 1.).abs() > rel || res > rel * scale {
        return Err(format!(
            "principal moment {moment}, axis {axis:?}, residual {res}: expected a nonnegative normalized eigenpair within {}",
            rel * scale
        ));
    }
    Ok(())
}

fn eigenpair_residual(inertia: [[f64; 3]; 3], moment: f64, axis: [f64; 3]) -> (f64, f64, f64) {
    let scale = inertia
        .iter()
        .flatten()
        .map(|v| v.abs())
        .fold(moment.abs(), f64::max);
    let res = inertia
        .iter()
        .zip(axis)
        .map(|(row, c)| (row.iter().zip(axis).map(|(a, b)| a * b).sum::<f64>() - moment * c).abs())
        .fold(0., f64::max);
    (PRINCIPAL_RELATIVE_ERROR, scale, res)
}

fn certify_orthogonal(axes: [[f64; 3]; 3]) -> Result<(), String> {
    for (left, right) in [(0, 1), (0, 2), (1, 2)] {
        let dot: f64 = axes[left].iter().zip(axes[right]).map(|(a, b)| a * b).sum();
        if dot.abs() > PRINCIPAL_RELATIVE_ERROR {
            return Err(format!(
                "principal axes {axes:?}, dot {dot}: expected an orthogonal basis within {PRINCIPAL_RELATIVE_ERROR}"
            ));
        }
    }
    Ok(())
}
#[cfg(test)]
#[path = "analytic_body_tests.rs"]
mod tests;

/// Integrate a multi-body collection into combined analytic properties, or `None` if empty.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "an entry point of the kernel tests against the OCCT oracle"
    )
)]
pub fn integrate_system<'a>(
    shapes: impl IntoIterator<Item = &'a Shape>,
) -> Result<Option<AnalyticBodyProperties>, String> {
    let mut shapes = shapes.into_iter();
    let Some(first) = shapes.next() else {
        return Ok(None);
    };
    integrate_nonempty(first, shapes).map(Some)
}
fn integrate_nonempty<'a>(
    first: &Shape,
    shapes: impl Iterator<Item = &'a Shape>,
) -> Result<AnalyticBodyProperties, String> {
    // Seed with the first integral to preserve the single-body result bit for bit.
    let mut volume = volume_integrals(first, "part body 0")?;
    let mut area = surface_integral(first)?;
    for (index, shape) in shapes.enumerate() {
        let component = volume_integrals(shape, &format!("part body {}", index + 1))?;
        volume.add(&component, 1.).map_err(|cause| {
            format!(
                "part body {}: expected composable analytic integrals: {cause}",
                index + 1
            )
        })?;
        area += surface_integral(shape)?;
    }
    completed_integrals(&volume, area)
}
/// Compute the total surface area of a B-rep `shape`.
pub fn surface_integral(shape: &Shape) -> Result<f64, String> {
    Ok(surface_integrals(shape)?.mass())
}
fn surface_integrals(shape: &Shape) -> Result<GProps, String> {
    let mut surface = GProps::new();
    BRepGProp::surface_properties(shape, &mut surface, false, false)
        .map_err(|cause| cause.to_string())?;
    Ok(surface)
}

/// Integrate an open surface body as a thin sheet of uniform `thickness`, from its exact faces.
/// `area` stays the modelled face area, not the two sides of the sheet.
/// Example: `integrate_sheet(&shell, 0.2)?` gives the unit-density integrals of a 2 mm sheet.
pub fn integrate_sheet(shape: &Shape, thickness: f64) -> Result<AnalyticBodyProperties, String> {
    let surface = surface_integrals(shape)?;
    let mut sheet = GProps::new();
    sheet.add(&surface, thickness).map_err(|cause| {
        format!("sheet thickness {thickness}: expected a positive finite thickness: {cause}")
    })?;
    completed_integrals(&sheet, surface.mass())
}

/// Compose cached per-body analytic properties into one unit-density system using the
/// parallel-axis theorem; preserves a single-body result bit-for-bit (#4366).
/// Example: `compose_body_properties(&[body_a, body_b])?`.
pub fn compose_body_properties(
    items: &[AnalyticBodyProperties],
) -> Result<Option<AnalyticBodyProperties>, String> {
    let Some((first, rest)) = items.split_first() else {
        return Ok(None);
    };
    if rest.is_empty() {
        return Ok(Some(first.clone()));
    }
    let (mut total, mut area) = (body_as_gprops(first), first.area);
    for (i, item) in rest.iter().enumerate() {
        add_body_gprops(&mut total, item, i + 1)?;
        area += item.area;
    }
    completed_integrals(&total, area).map(Some)
}

fn add_body_gprops(
    total: &mut GProps,
    item: &AnalyticBodyProperties,
    index: usize,
) -> Result<(), String> {
    total
        .add(&body_as_gprops(item), 1.0)
        .map_err(|c| format!("part body {index}: expected composable analytic integrals: {c}"))
}

fn body_as_gprops(item: &AnalyticBodyProperties) -> GProps {
    centroidal_gprops(item.geometry.volume, item.geometry.centroid, item.inertia)
}

/// Build kernel integrals from a mass and its inertia about `centroid`.
pub(super) fn centroidal_gprops(mass: f64, centroid: [f64; 3], inertia: [[f64; 3]; 3]) -> GProps {
    let [x, y, z] = centroid;
    let mut props = GProps::with_location(martensite_tkmath::gp::Point3::new(x, y, z));
    props.dim = mass;
    props.inertia = martensite_tkmath::gp::Matrix3::new(inertia);
    props
}
